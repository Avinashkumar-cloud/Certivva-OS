use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let git_dir = Path::new("../.git");
    let head_path = git_dir.join("HEAD");
    println!("cargo:rerun-if-changed={}", head_path.display());

    if let Ok(head_contents) = fs::read_to_string(&head_path)
        && let Some(ref_path) = head_contents.trim().strip_prefix("ref: ")
    {
        println!(
            "cargo:rerun-if-changed={}",
            git_dir.join(ref_path).display()
        );
    }

    let build_id = git_build_id().unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=CERTIVVA_BUILD_ID={build_id}");
}

fn git_build_id() -> Option<String> {
    let out = Command::new("git")
        .args(["-C", "..", "rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut hash = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if hash.is_empty() {
        return None;
    }
    if let Ok(status) = Command::new("git")
        .args(["-C", "..", "status", "--porcelain"])
        .output()
        && status.status.success()
        && !status.stdout.is_empty()
    {
        hash.push_str("-dirty");
    }
    Some(hash)
}
