use std::fs;
use std::path::Path;

// Written only when a folder has no .gitignore yet, right before its first commit.
const DEFAULT_GITIGNORE: &str = "\
node_modules/
dist/
build/
target/
.svelte-kit/
.next/
.dart_tool/
__pycache__/
.venv/
venv/
.netlify/
.env
.env.*
!.env.example
*.pem
*.key
.DS_Store
Thumbs.db
";

const SAFE_ENV_TEMPLATES: &[&str] = &[".env.example", ".env.sample", ".env.template"];
const SENSITIVE_EXTENSIONS: &[&str] = &[".pem", ".key", ".p12", ".pfx", ".keystore", ".jks"];
const SENSITIVE_NAMES: &[&str] = &[
    "id_rsa",
    "id_ed25519",
    "credentials.json",
    "service-account.json",
    "secrets.json",
];

/// Returns the subset of `paths` that look like secrets (env files, private keys, credentials).
/// Env templates such as `.env.example` are allowed.
pub fn find_sensitive_paths(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|path| is_sensitive_path(path))
        .cloned()
        .collect()
}

/// Creates a conservative `.gitignore` if the folder has none, so dependencies and secrets
/// are never swept into an initial commit.
pub fn ensure_gitignore(dir: &Path) -> Result<(), String> {
    let target = dir.join(".gitignore");
    if target.exists() {
        return Ok(());
    }
    fs::write(&target, DEFAULT_GITIGNORE)
        .map_err(|e| format!("Impossible de créer le .gitignore : {}", e))
}

fn is_sensitive_path(path: &str) -> bool {
    let name = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
        .to_lowercase();

    if SAFE_ENV_TEMPLATES.contains(&name.as_str()) {
        return false;
    }
    if name == ".env" || name.starts_with(".env.") {
        return true;
    }
    SENSITIVE_NAMES.contains(&name.as_str())
        || SENSITIVE_EXTENSIONS.iter().any(|ext| name.ends_with(ext))
}
