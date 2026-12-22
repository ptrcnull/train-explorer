use std::{path::PathBuf, process::Command};

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let git_path = match std::env::var("CARGO_PKG_NAME") {
        Ok(name) if name == "client" => "../.git",
        _ => ".git",
    };
    let git_dir = manifest_dir.join(git_path);

    println!("cargo::rerun-if-changed={git_path}");
    println!("cargo::rerun-if-changed=.");
    println!("cargo::rerun-if-env-changed=BUILD_COMMIT_SHA");
    println!("cargo::rerun-if-env-changed=BUILD_COMMIT_DATE");
    println!("cargo::rerun-if-env-changed=BUILD_VERSION");

    if let Ok(value) = std::env::var("BUILD_VERSION") {
        println!("cargo::rustc-env=BUILD_VERSION={value}");
        return;
    }

    if let Ok(sha) = std::env::var("BUILD_COMMIT_SHA")
        && let Ok(date) = std::env::var("BUILD_COMMIT_DATE")
    {
        println!("cargo::rustc-env=BUILD_COMMIT_SHA={sha}");
        println!("cargo::rustc-env=BUILD_COMMIT_DATE={date}");
        return;
    }

    if !git_dir.exists() {
        eprintln!("[build.rs] building outside of Git");
        return;
    };

    let Ok(commit_out) = Command::new("git")
        .arg("rev-list")
        .arg("--max-count=1")
        .arg("--no-commit-header")
        .arg("--pretty=format:%h%x00%as")
        .arg("HEAD")
        .output()
    else {
        eprintln!("[build.rs] could not run git rev-list");
        return;
    };
    let commit_data = String::from_utf8_lossy_owned(commit_out.stdout);
    let mut splat = commit_data.split("\x00");
    let Some(sha) = splat.next() else {
        return;
    };
    let Some(date) = splat.next() else {
        return;
    };

    println!("cargo::rustc-env=BUILD_COMMIT_SHA={sha}");
    println!("cargo::rustc-env=BUILD_COMMIT_DATE={date}");

    let Ok(output) = Command::new("git")
        .arg("status")
        .arg("--porcelain")
        .output()
    else {
        eprintln!("[build.rs] could not run git status");
        return;
    };

    if !output.stdout.is_empty() {
        println!("cargo::rustc-env=BUILD_COMMIT_DIRTY=1");
    }

    // let Ok(head) = std::fs::read_to_string(git_dir.join("HEAD")) else {
    //     eprintln!("[build.rs] could not read Git HEAD, skipping version information");
    //     println!("cargo::rustc-env=BUILD_COMMIT=unknown");
    //     return;
    // };

    // let commit = if let Some(git_ref) = head.trim().strip_prefix("ref: ") {
    //     std::fs::read_to_string(git_dir.join(git_ref)).expect("could not read git ref")
    // } else {
    //     head
    // };

    // println!("cargo::rustc-env=BUILD_COMMIT={commit}");
}
