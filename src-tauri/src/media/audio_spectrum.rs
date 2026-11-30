use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, State};

#[cfg(windows)]
use std::f32::consts::PI;
#[cfg(windows)]
use std::thread;
#[cfg(windows)]
use std::time::Duration;
#[cfg(windows)]
use tauri::Emitter;

pub const AUDIO_LEVELS_EVENT: &str = "media:audio-levels";

/// Controls whether the background WASAPI loopback thread actively captures audio.
pub struct AudioSpectrumState {
    active: Arc<AtomicBool>,
    started: AtomicBool,
}

impl Default for AudioSpectrumState {
    fn default() -> Self {
        Self {
            active: Arc::new(AtomicBool::new(false)),
            started: AtomicBool::new(false),
        }
    }
}

/// Enables or pauses real-time system audio level capture so idle playback uses zero CPU.
#[tauri::command]
pub fn set_audio_spectrum_active(
    app: AppHandle,
    state: State<'_, AudioSpectrumState>,
    active: bool,
) {
    state.active.store(active, Ordering::Relaxed);
    if !active {
        return;
    }
    if state
        .started
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        spawn_capture_thread(app, Arc::clone(&state.active));
    }
}

#[cfg(not(windows))]
fn spawn_capture_thread(_app: AppHandle, _active: Arc<AtomicBool>) {}

#[cfg(windows)]
fn spawn_capture_thread(app: AppHandle, active: Arc<AtomicBool>) {
    let _ = thread::Builder::new()
        .name("elmasdeck-audio-spectrum".to_string())
        .spawn(move || run_capture_supervisor(app, active));
}

#[cfg(windows)]
fn run_capture_supervisor(app: AppHandle, active: Arc<AtomicBool>) {
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    // SAFETY: Standard COM initialization for this long-lived dedicated worker thread.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };

    loop {
        if !active.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(140));
            continue;
        }
        if let Err(_err) = capture_until_inactive_or_invalidated(&app, &active) {
            let _ = app.emit(AUDIO_LEVELS_EVENT, [0.0_f32; 3]);
            thread::sleep(Duration::from_millis(800));
        }
    }
}

#[cfg(windows)]
#[derive(Clone, Copy)]
enum SampleEncoding {
    Float32,
    Pcm16,
}

#[cfg(windows)]
struct StreamFormat {
    sample_rate: f32,
    channels: usize,
    encoding: SampleEncoding,
}

#[cfg(windows)]
struct ThreeBandAnalyzer {
    alpha_low: f32,
    alpha_mid: f32,
    lp_low: f32,
    lp_mid: f32,
    peaks: [f32; 3],
    smoothed: [f32; 3],
}

#[cfg(windows)]
impl ThreeBandAnalyzer {
    fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        Self {
            alpha_low: 1.0 - (-2.0 * PI * 210.0 / sr).exp(),
            alpha_mid: 1.0 - (-2.0 * PI * 2_200.0 / sr).exp(),
            lp_low: 0.0,
            lp_mid: 0.0,
            peaks: [0.08, 0.08, 0.08],
            smoothed: [0.0; 3],
        }
    }

    fn process_mono(&mut self, samples: &[f32]) -> [f32; 3] {
        if samples.is_empty() {
            return self.decay_frame();
        }
        let mut energy = [0.0_f32; 3];
        for &sample in samples {
            self.lp_low += self.alpha_low * (sample - self.lp_low);
            self.lp_mid += self.alpha_mid * (sample - self.lp_mid);
            let low = self.lp_low;
            let mid = self.lp_mid - self.lp_low;
            let high = sample - self.lp_mid;
            energy[0] += low * low;
            energy[1] += mid * mid;
            energy[2] += high * high;
        }
        let count = samples.len() as f32;
        // Spectral tilt compensation so bass, vocals/snare, and hi-hats feel equally responsive.
        let weights = [1.05_f32, 1.9, 3.4];
        let mut out = [0.0_f32; 3];
        for i in 0..3 {
            let rms = (energy[i] / count).sqrt() * weights[i];
            self.peaks[i] = (self.peaks[i] * 0.985).max(rms).max(0.035);
            let normalized = (rms / self.peaks[i]).clamp(0.0, 1.0).powf(0.78);
            let rate = if normalized > self.smoothed[i] { 0.68 } else { 0.24 };
            self.smoothed[i] += (normalized - self.smoothed[i]) * rate;
            out[i] = self.smoothed[i];
        }
        out
    }

    fn decay_frame(&mut self) -> [f32; 3] {
        for value in &mut self.smoothed {
            *value *= 0.72;
            if *value < 0.01 {
                *value = 0.0;
            }
        }
        self.smoothed
    }
}

#[cfg(windows)]
fn parse_mix_format(ptr: *const windows::Win32::Media::Audio::WAVEFORMATEX) -> Option<StreamFormat> {
    use windows::Win32::Media::Audio::WAVEFORMATEXTENSIBLE;

    const WAVE_FORMAT_PCM: u16 = 1;
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;

    if ptr.is_null() {
        return None;
    }
    // SAFETY: GetMixFormat returns a valid WAVEFORMATEX pointer owned until CoTaskMemFree.
    let fmt = unsafe { std::ptr::read_unaligned(ptr) };
    let channels = fmt.nChannels as usize;
    if channels == 0 {
        return None;
    }

    let encoding = match fmt.wFormatTag {
        WAVE_FORMAT_IEEE_FLOAT if fmt.wBitsPerSample == 32 => SampleEncoding::Float32,
        WAVE_FORMAT_PCM if fmt.wBitsPerSample == 16 => SampleEncoding::Pcm16,
        WAVE_FORMAT_EXTENSIBLE => {
            // SAFETY: WAVE_FORMAT_EXTENSIBLE guarantees the buffer is at least WAVEFORMATEXTENSIBLE.
            let ext = unsafe { std::ptr::read_unaligned(ptr as *const WAVEFORMATEXTENSIBLE) };
            let subformat_id = ext.SubFormat.data1;
            if subformat_id == 3 && fmt.wBitsPerSample == 32 {
                SampleEncoding::Float32
            } else if subformat_id == 1 && fmt.wBitsPerSample == 16 {
                SampleEncoding::Pcm16
            } else {
                return None;
            }
        }
        _ => return None,
    };

    Some(StreamFormat {
        sample_rate: fmt.nSamplesPerSec as f32,
        channels,
        encoding,
    })
}

#[cfg(windows)]
fn decode_mono_samples(
    data: *const u8,
    frames: usize,
    format: &StreamFormat,
    out: &mut Vec<f32>,
) {
    if data.is_null() || frames == 0 {
        return;
    }
    let ch = format.channels;
    let inv_ch = 1.0 / ch as f32;
    match format.encoding {
        SampleEncoding::Float32 => {
            let total = frames * ch;
            // SAFETY: WASAPI GetBuffer guarantees frames * channels f32 samples when Float32.
            let slice = unsafe { std::slice::from_raw_parts(data as *const f32, total) };
            for frame in slice.chunks_exact(ch) {
                let sum: f32 = frame.iter().copied().sum();
                out.push(sum * inv_ch);
            }
        }
        SampleEncoding::Pcm16 => {
            let total = frames * ch;
            // SAFETY: WASAPI GetBuffer guarantees frames * channels i16 samples when Pcm16.
            let slice = unsafe { std::slice::from_raw_parts(data as *const i16, total) };
            for frame in slice.chunks_exact(ch) {
                let sum: f32 = frame.iter().map(|&s| s as f32 / 32768.0).sum();
                out.push(sum * inv_ch);
            }
        }
    }
}

#[cfg(windows)]
fn capture_until_inactive_or_invalidated(
    app: &AppHandle,
    active: &AtomicBool,
) -> windows::core::Result<()> {
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
        MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_LOOPBACK,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};

    // SAFETY: Standard WASAPI loopback initialization on the default playback endpoint.
    let (client, capture, format) = unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let mix_ptr = client.GetMixFormat()?;
        let parsed = parse_mix_format(mix_ptr);
        let init_result = client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK,
            300_000,
            0,
            mix_ptr,
            None,
        );
        CoTaskMemFree(Some(mix_ptr as *const _));
        init_result?;
        let Some(format) = parsed else {
            return Ok(());
        };
        let capture: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        (client, capture, format)
    };

    let mut analyzer = ThreeBandAnalyzer::new(format.sample_rate);
    let mut mono_buf: Vec<f32> = Vec::with_capacity(2048);

    while active.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(33));
        mono_buf.clear();

        // Drain all queued WASAPI packets from the last ~33ms window.
        loop {
            // SAFETY: capture is a valid active IAudioCaptureClient on this thread.
            let packet_frames = unsafe { capture.GetNextPacketSize()? };
            if packet_frames == 0 {
                break;
            }
            let mut data_ptr = std::ptr::null_mut();
            let mut num_frames = 0_u32;
            let mut flags = 0_u32;
            // SAFETY: Paired with ReleaseBuffer right below.
            unsafe {
                capture.GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)?;
            }
            let is_silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;
            if !is_silent {
                decode_mono_samples(data_ptr, num_frames as usize, &format, &mut mono_buf);
            }
            // SAFETY: Releases the exact frame count acquired by GetBuffer.
            unsafe { capture.ReleaseBuffer(num_frames)? };
        }

        let levels = analyzer.process_mono(&mono_buf);
        let _ = app.emit(AUDIO_LEVELS_EVENT, levels);
    }

    // SAFETY: Clean shutdown of WASAPI stream when playback pauses.
    unsafe {
        let _ = client.Stop();
    }
    let _ = app.emit(AUDIO_LEVELS_EVENT, [0.0_f32; 3]);
    Ok(())
}
