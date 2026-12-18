use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let git_path = match std::env::var("CARGO_PKG_NAME") {
        Ok(name) if name == "client" => "../.git",
        _ => ".git",
    };
    let git_dir = manifest_dir.join(git_path);

    println!("cargo::rerun-if-changed={git_path}");
    println!("cargo::rerun-if-env-changed=BUILD_COMMIT");

    if let Ok(value) = std::env::var("BUILD_COMMIT") {
        println!("cargo::rustc-env=BUILD_COMMIT={value}");
        return;
    }

    if !git_dir.exists() {
        eprintln!("[build.rs] building outside of Git");
        println!("cargo::rustc-env=BUILD_COMMIT=unknown");
        return;
    };

    let Ok(head) = std::fs::read_to_string(git_dir.join("HEAD")) else {
        eprintln!("[build.rs] could not read Git HEAD, skipping version information");
        println!("cargo::rustc-env=BUILD_COMMIT=unknown");
        return;
    };

    let commit = if let Some(git_ref) = head.trim().strip_prefix("ref: ") {
        std::fs::read_to_string(git_dir.join(git_ref)).expect("could not read git ref")
    } else {
        head
    };

    println!("cargo::rustc-env=BUILD_COMMIT={commit}");
}
