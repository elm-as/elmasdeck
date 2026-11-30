use std::path::{Path, PathBuf};

use serde::Serialize;

/// Installed IDE descriptor exposed to the frontend onboarding and settings UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedIde {
    pub id: String,
    pub label: String,
    pub path: String,
    pub available: bool,
}

#[derive(Clone, Copy)]
enum BaseDir {
    LocalAppData,
    ProgramFiles,
}

struct IdeSpec {
    id: &'static str,
    label: &'static str,
    bin_names: &'static [&'static str],
    candidates: &'static [(BaseDir, &'static str)],
}

const IDE_SPECS: &[IdeSpec] = &[
    IdeSpec {
        id: "agy",
        label: "Antigravity",
        bin_names: &["agy.exe", "agy.cmd", "agy"],
        candidates: &[
            (BaseDir::LocalAppData, r"agy\bin\agy.exe"),
            (BaseDir::LocalAppData, r"Programs\Antigravity\Antigravity.exe"),
            (BaseDir::LocalAppData, r"Programs\Antigravity\bin\agy.exe"),
            (BaseDir::LocalAppData, r"Programs\Antigravity\bin\agy.cmd"),
            (BaseDir::ProgramFiles, r"Antigravity\Antigravity.exe"),
        ],
    },
    IdeSpec {
        id: "code",
        label: "VS Code",
        bin_names: &["code.cmd", "code.exe", "code"],
        candidates: &[
            (BaseDir::LocalAppData, r"Programs\Microsoft VS Code\bin\code.cmd"),
            (BaseDir::LocalAppData, r"Programs\Microsoft VS Code\Code.exe"),
            (BaseDir::ProgramFiles, r"Microsoft VS Code\bin\code.cmd"),
            (BaseDir::ProgramFiles, r"Microsoft VS Code\Code.exe"),
        ],
    },
    IdeSpec {
        id: "cursor",
        label: "Cursor",
        bin_names: &["cursor.cmd", "cursor.exe", "cursor"],
        candidates: &[
            (BaseDir::LocalAppData, r"Programs\cursor\resources\app\bin\cursor.cmd"),
            (BaseDir::LocalAppData, r"Programs\cursor\Cursor.exe"),
            (BaseDir::LocalAppData, r"Programs\Cursor\resources\app\bin\cursor.cmd"),
            (BaseDir::LocalAppData, r"Programs\Cursor\Cursor.exe"),
            (BaseDir::ProgramFiles, r"Cursor\Cursor.exe"),
        ],
    },
];

/// Probes `PATH` directories first, then explicit installation paths for a matching executable.
pub fn probe_ide_candidates(
    bin_names: &[&str],
    path_dirs: &[PathBuf],
    explicit_candidates: &[PathBuf],
) -> Option<PathBuf> {
    for dir in path_dirs {
        for bin in bin_names {
            let candidate = dir.join(bin);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    explicit_candidates.iter().find(|path| path.is_file()).cloned()
}

fn expand_spec_candidates(
    spec: &IdeSpec,
    local_app_data: Option<&Path>,
    program_files: Option<&Path>,
) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for (base_kind, rel) in spec.candidates {
        let base = match base_kind {
            BaseDir::LocalAppData => local_app_data,
            BaseDir::ProgramFiles => program_files,
        };
        if let Some(root) = base {
            paths.push(root.join(rel));
        }
    }
    paths
}

/// Probes installed IDEs (`agy`, `code`, `cursor`) against supplied `PATH` and Windows root dirs.
pub fn detect_ides_with_env(
    path_dirs: &[PathBuf],
    local_app_data: Option<&Path>,
    program_files: Option<&Path>,
) -> Vec<DetectedIde> {
    IDE_SPECS
        .iter()
        .map(|spec| {
            let explicit = expand_spec_candidates(spec, local_app_data, program_files);
            let matched = probe_ide_candidates(spec.bin_names, path_dirs, &explicit);
            let path = matched
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            DetectedIde {
                id: spec.id.to_string(),
                label: spec.label.to_string(),
                path,
                available: matched.is_some(),
            }
        })
        .collect()
}

fn collect_system_path_dirs() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|raw| std::env::split_paths(&raw).collect())
        .unwrap_or_default()
}

/// Resolves the executable path or fallback command name to launch the requested IDE.
pub fn resolve_ide_launch_target(ide: &str) -> String {
    let normalized = ide.trim().to_ascii_lowercase();
    let target_id = match normalized.as_str() {
        "cursor" => "cursor",
        "agy" => "agy",
        _ => "code",
    };
    let path_dirs = collect_system_path_dirs();
    let local_app = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let prog_files = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let detected = detect_ides_with_env(&path_dirs, local_app.as_deref(), prog_files.as_deref());

    detected
        .into_iter()
        .find(|entry| entry.id == target_id && entry.available && !entry.path.is_empty())
        .map(|entry| entry.path)
        .unwrap_or_else(|| target_id.to_string())
}

/// Probes installed Windows code editors (`agy`, `code`, `cursor`) on `PATH` and standard paths.
pub fn detect_installed_ides() -> Vec<DetectedIde> {
    let path_dirs = collect_system_path_dirs();
    let local_app = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let prog_files = std::env::var_os("ProgramFiles").map(PathBuf::from);
    detect_ides_with_env(
        &path_dirs,
        local_app.as_deref(),
        prog_files.as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System time after epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "elmasdeck_ide_test_{}_{}_{}",
            label,
            std::process::id(),
            nanos
        ))
    }

    #[test]
    fn detects_ide_from_mock_path_dir() {
        let root = unique_temp_dir("path");
        let bin_dir = root.join("bin");
        fs::create_dir_all(&bin_dir).expect("Create mock PATH dir");
        let agy_bin = bin_dir.join("agy.exe");
        let code_bin = bin_dir.join("code.cmd");
        fs::write(&agy_bin, b"").expect("Write mock agy.exe");
        fs::write(&code_bin, b"").expect("Write mock code.cmd");

        let results = detect_ides_with_env(&[bin_dir], None, None);
        assert_eq!(results.len(), 3);
        assert!(results[0].available);
        assert_eq!(results[0].id, "agy");
        assert_eq!(results[0].path, agy_bin.to_string_lossy());
        assert!(results[1].available);
        assert_eq!(results[1].id, "code");
        assert_eq!(results[1].path, code_bin.to_string_lossy());
        assert!(!results[2].available);
        assert_eq!(results[2].id, "cursor");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn falls_back_to_explicit_localappdata_candidates() {
        let root = unique_temp_dir("localappdata");
        let agy_exe = root.join("agy").join("bin").join("agy.exe");
        let vscode_exe = root.join("Programs").join("Microsoft VS Code").join("Code.exe");
        fs::create_dir_all(agy_exe.parent().unwrap()).expect("Create agy dir");
        fs::create_dir_all(vscode_exe.parent().unwrap()).expect("Create vscode dir");
        fs::write(&agy_exe, b"").expect("Write agy exe");
        fs::write(&vscode_exe, b"").expect("Write vscode exe");

        let results = detect_ides_with_env(&[], Some(&root), None);
        assert!(results[0].available);
        assert_eq!(results[0].path, agy_exe.to_string_lossy());
        assert!(results[1].available);
        assert_eq!(results[1].path, vscode_exe.to_string_lossy());
        assert!(!results[2].available);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn returns_unavailable_when_no_candidate_exists() {
        let results = detect_ides_with_env(&[], None, None);
        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|ide| !ide.available && ide.path.is_empty()));
    }

    #[test]
    fn serializes_detected_ide_in_camel_case() {
        let item = DetectedIde {
            id: "agy".to_string(),
            label: "Antigravity".to_string(),
            path: r"C:\Tools\agy.exe".to_string(),
            available: true,
        };
        let json = serde_json::to_string(&item).expect("Serialize DetectedIde");
        assert!(json.contains("\"id\":\"agy\""));
        assert!(json.contains("\"label\":\"Antigravity\""));
        assert!(json.contains("\"path\":"));
        assert!(json.contains("\"available\":true"));
    }
}
