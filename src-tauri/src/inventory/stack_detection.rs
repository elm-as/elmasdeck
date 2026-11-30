use std::fs;
use std::path::Path;

use serde_json::Value;

/// Detects whether a project ships an admin area, based on common route/component folders.
pub fn detect_local_admin_route(dir: &Path) -> bool {
    let direct_candidates = [
        "src/admin",
        "src/domains/admin",
        "src/components/admin",
        "src/pages/admin",
        "src/routes/admin",
        "app/admin",
        "pages/admin",
    ];
    if direct_candidates.iter().any(|rel| dir.join(rel).exists()) {
        return true;
    }

    ["src/pages", "src/views", "src/routes"].iter().any(|rel| {
        let Ok(entries) = fs::read_dir(dir.join(rel)) else {
            return false;
        };
        entries
            .flatten()
            .any(|e| e.file_name().to_string_lossy().to_lowercase().contains("admin"))
    })
}

/// Reads `package.json` and returns (stacks, script names, preferred dev command).
pub fn inspect_package_json(dir: &Path) -> (Vec<String>, Vec<String>, Option<String>) {
    let Ok(raw) = fs::read_to_string(dir.join("package.json")) else {
        return (Vec::new(), Vec::new(), None);
    };
    let Ok(json) = serde_json::from_str::<Value>(&raw) else {
        return (vec!["Node".to_string()], Vec::new(), None);
    };

    let mut stacks = detect_js_frameworks(&json);
    if stacks.is_empty() {
        stacks.push("Node".to_string());
    }
    let scripts = extract_scripts(&json);
    let manager = if dir.join("pnpm-lock.yaml").is_file() { "pnpm" } else { "npm" };
    let dev_cmd = pick_dev_command(manager, &scripts);
    (stacks, scripts, dev_cmd)
}

/// Detects non-JavaScript stacks and hosting configs from marker files.
pub fn detect_non_node_stacks(dir: &Path) -> Vec<String> {
    let markers: [(&str, bool); 8] = [
        ("Flutter", dir.join("pubspec.yaml").is_file()),
        ("Rust", dir.join("Cargo.toml").is_file()),
        ("Python", dir.join("pyproject.toml").is_file() || dir.join("requirements.txt").is_file()),
        ("Go", dir.join("go.mod").is_file()),
        ("Render", dir.join("render.yaml").is_file()),
        (
            "Railway",
            dir.join("railway.json").is_file()
                || dir.join("railway.toml").is_file()
                || dir.join("railway-server").is_dir(),
        ),
        ("Supabase", dir.join("supabase").is_dir()),
        ("Docker", dir.join("Dockerfile").is_file()),
    ];
    let mut stacks: Vec<String> = markers
        .iter()
        .filter(|(_, present)| *present)
        .map(|(label, _)| label.to_string())
        .collect();

    if stacks.is_empty() && dir.join("index.html").is_file() {
        stacks.push("Static HTML".to_string());
    }
    stacks
}

/// Guesses a run command for projects without npm scripts.
pub fn infer_fallback_dev_command(dir: &Path, stacks: &[String]) -> Option<String> {
    if stacks.iter().any(|s| s == "Flutter") {
        return Some("flutter run".to_string());
    }
    if stacks.iter().any(|s| s == "Rust") {
        return Some("cargo run".to_string());
    }
    if dir.join("main.py").is_file() {
        return Some("python main.py".to_string());
    }
    if dir.join("app.py").is_file() {
        return Some("python app.py".to_string());
    }
    None
}

fn detect_js_frameworks(pkg: &Value) -> Vec<String> {
    let has_dep = |needle: &str| -> bool {
        ["dependencies", "devDependencies"].iter().any(|section| {
            pkg.get(section)
                .and_then(|obj| obj.as_object())
                .map(|map| map.keys().any(|k| k.contains(needle)))
                .unwrap_or(false)
        })
    };

    let mut found = Vec::new();
    if has_dep("@tauri-apps/") {
        found.push("Tauri".to_string());
    }
    let ui_framework = ["next", "svelte", "react", "vue"]
        .into_iter()
        .find(|needle| has_dep(needle));
    match ui_framework {
        Some("next") => found.push("Next.js".to_string()),
        Some("svelte") => found.push("Svelte".to_string()),
        Some("react") => found.push("React".to_string()),
        Some("vue") => found.push("Vue".to_string()),
        _ => {}
    }
    if has_dep("vite") && ui_framework != Some("next") {
        found.push("Vite".to_string());
    }
    if has_dep("typescript") {
        found.push("TS".to_string());
    }
    found
}

fn extract_scripts(pkg: &Value) -> Vec<String> {
    pkg.get("scripts")
        .and_then(|v| v.as_object())
        .map(|map| map.keys().cloned().collect())
        .unwrap_or_default()
}

fn pick_dev_command(manager: &str, scripts: &[String]) -> Option<String> {
    let candidate = ["tauri:dev", "dev", "start", "serve", "preview"]
        .into_iter()
        .find(|name| scripts.iter().any(|s| s == name))?;
    if candidate == "dev" && manager == "pnpm" {
        return Some("pnpm dev".to_string());
    }
    Some(format!("{} run {}", manager, candidate))
}
