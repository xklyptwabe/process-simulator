use std::path::PathBuf;
use std::process::Command;

fn  main() {
    let manifest_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let stub_dir = manifest_dir.join("../stub");
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    // Separate target dir: the outer build holds the lock on the default one.
    let target_dir = out_dir.join("stub-target");

    println!("cargo:rerun-if-changed={}", stub_dir.join("src").display());
    println!(
        "cargo:rerun-if-changed={}",
        stub_dir.join("Cargo.toml").display()
    );

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--release", "--locked"])
        .arg("--manifest-path")
        .arg(stub_dir.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target_dir)
        .status()
        .expect("failed to run cargo to build the Stub");
    assert!(status.success(), "building the Stub failed");

    let stub_exe = target_dir
        .join("release")
        .join("process-simulator-stub.exe");
    println!("cargo:rustc-env=STUB_EXE={}", stub_exe.display());
}
