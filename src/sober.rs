use std::path::Path;
use std::process::{Command, Stdio};

pub const SOBER_APP: &str = "org.vinegarhq.Sober"; // flatpak app id
const SOBER_STATE: &str = ".var/app/org.vinegarhq.Sober/data/sober/state"; // v1.app_version is the roblox it has
const WANTS: &str = "roblox.txt"; // in the edition folder, the roblox this build was baked for

fn version_parts(s: &str) -> Vec<u64> {
    s.trim().split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

pub fn sober_version(home: &Path) -> Option<String> {
    let text = std::fs::read_to_string(home.join(SOBER_STATE)).ok()?;
    let rest = &text[text.find("\"app_version\"")? + 13..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let v = &rest[..rest.find('"')?];
    (!v.is_empty()).then(|| v.to_string())
}

pub fn sober_behind(home: &Path, edition: &Path) -> Option<(String, String)> {
    let want = std::fs::read_to_string(edition.join(WANTS)).ok()?.trim().to_string();
    let have = sober_version(home)?;
    (!want.is_empty() && version_parts(&have) < version_parts(&want)).then_some((have, want))
}

pub fn update_sober() -> Result<(), String> {
    let out = Command::new("flatpak")
        .args(["update", "-y", "--noninteractive", SOBER_APP])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("flatpak: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let line: String = err.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").chars().take(160).collect();
    Err(if line.is_empty() { format!("flatpak update failed ({})", out.status) } else { line })
}
