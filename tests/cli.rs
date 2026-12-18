use std::process::Command;

#[test]
fn version_flag_prints_crate_and_version() {
    let out = Command::new(env!("CARGO_BIN_EXE_ward"))
        .arg("--version")
        .output()
        .expect("failed to run ward --version");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(env!("CARGO_PKG_NAME")));
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}
