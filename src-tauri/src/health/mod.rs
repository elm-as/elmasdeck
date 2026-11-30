use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use reqwest::Client;
use serde::Serialize;
use tokio::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteHealth {
    pub url: String,
    pub ok: bool,
    pub status_code: Option<u16>,
    pub latency_ms: Option<u128>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivePort {
    pub port: u16,
    pub pid: u32,
    pub process_name: String,
    pub address: String,
}

/// Checks HTTP reachability and response latency for a batch of live URLs concurrently.
#[tauri::command]
pub async fn check_sites_health(urls: Vec<String>) -> Result<Vec<SiteHealth>, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("ElmasDeck-HealthCheck/0.1")
        .build()
        .map_err(|e| format!("Erreur client HTTP : {}", e))?;

    let mut handles = Vec::with_capacity(urls.len());
    for url in urls {
        let client_ref = client.clone();
        handles.push(tokio::spawn(async move { ping_url(&client_ref, url).await }));
    }

    let mut results = Vec::new();
    for handle in handles {
        if let Ok(item) = handle.await {
            results.push(item);
        }
    }
    Ok(results)
}

async fn ping_url(client: &Client, url: String) -> SiteHealth {
    let start = Instant::now();
    match client.get(&url).send().await {
        Ok(resp) => {
            let code = resp.status().as_u16();
            SiteHealth {
                url,
                ok: resp.status().is_success() || resp.status().is_redirection(),
                status_code: Some(code),
                latency_ms: Some(start.elapsed().as_millis()),
                error: None,
            }
        }
        Err(err) => SiteHealth {
            url,
            ok: false,
            status_code: None,
            latency_ms: None,
            error: Some(err.to_string()),
        },
    }
}

/// Lists active TCP listening ports (>= 1024) on the local machine with their owning process.
#[tauri::command]
pub async fn list_active_ports() -> Result<Vec<ActivePort>, String> {
    let netstat_out = run_hidden("netstat", &["-ano", "-p", "TCP"]).await?;
    let pid_names = load_process_map().await;

    let mut seen_ports = HashSet::new();
    let mut ports = Vec::new();

    for line in netstat_out.lines() {
        let Some((address, port, pid)) = parse_listening_line(line) else {
            continue;
        };
        if port < 1024 || !seen_ports.insert(port) {
            continue;
        }
        let process_name = pid_names
            .get(&pid)
            .cloned()
            .unwrap_or_else(|| format!("PID {}", pid));

        ports.push(ActivePort {
            port,
            pid,
            process_name,
            address,
        });
    }

    ports.sort_by_key(|p| p.port);
    Ok(ports)
}

fn parse_listening_line(line: &str) -> Option<(String, u16, u32)> {
    let cols: Vec<&str> = line.split_whitespace().collect();
    if cols.len() < 5 || cols[0] != "TCP" || cols[3] != "LISTENING" {
        return None;
    }
    let local_addr = cols[1];
    let (addr, port_str) = local_addr.rsplit_once(':')?;
    let port: u16 = port_str.parse().ok()?;
    let pid: u32 = cols[4].parse().ok()?;
    Some((addr.to_string(), port, pid))
}

async fn load_process_map() -> HashMap<u32, String> {
    let Ok(raw) = run_hidden("tasklist", &["/FO", "CSV", "/NH"]).await else {
        return HashMap::new();
    };
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split("\",\"").collect();
        if parts.len() < 2 {
            continue;
        }
        let name = parts[0].trim_start_matches('"').to_string();
        if let Ok(pid) = parts[1].trim_matches('"').parse::<u32>() {
            map.insert(pid, name);
        }
    }
    map
}

async fn run_hidden(program: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("Échec exécution {}: {}", program, e))?;

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
