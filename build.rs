use std::path::PathBuf;

fn get_git_dir() -> Option<PathBuf> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let dir = manifest_dir.join(".git");
    if dir.exists() {
        return Some(dir);
    };

    let dir = manifest_dir.join("../.git");
    if dir.exists() {
        return Some(dir);
    };

    return None;
}

fn main() {
    if let Ok(value) = std::env::var("BUILD_COMMIT") {
        println!("cargo::rustc-env=BUILD_COMMIT={value}");
        return;
    }

    let Some(git_dir) = get_git_dir() else {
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
