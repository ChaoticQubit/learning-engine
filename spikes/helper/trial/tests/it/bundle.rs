#![cfg(target_os = "macos")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::bench::{APP, Bench, READER};

fn run(program: &str, args: &[&std::ffi::OsStr]) -> bool {
    Command::new(program)
        .args(args)
        .output()
        .expect("run")
        .status
        .success()
}

fn signed_bundle(at: &Path) -> PathBuf {
    let binaries = at.join("Contents/MacOS");
    fs::create_dir_all(&binaries).expect("bundle");
    fs::copy(APP, binaries.join("app")).expect("copy");
    let plist = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict>\
        <key>CFBundleExecutable</key><string>app</string>\
        <key>CFBundleIdentifier</key><string>trial.helper</string></dict></plist>";
    fs::write(at.join("Contents/Info.plist"), plist).expect("plist");
    assert!(run(
        "codesign",
        &["-s".as_ref(), "-".as_ref(), "--force".as_ref(), at.as_ref()]
    ));
    binaries.join("app")
}

fn verifies(bundle: &Path) -> bool {
    let args = [
        "--verify".as_ref(),
        "--deep".as_ref(),
        "--strict".as_ref(),
        bundle.as_os_str(),
    ];
    run("codesign", &args)
}

fn quarantined(file: &Path) -> bool {
    run(
        "xattr",
        &[
            "-p".as_ref(),
            "com.apple.quarantine".as_ref(),
            file.as_ref(),
        ],
    )
}

fn mark(file: &Path) {
    let value = "0081;00000000;Safari;";
    let args = [
        "-w".as_ref(),
        "com.apple.quarantine".as_ref(),
        value.as_ref(),
        file.as_os_str(),
    ];
    assert!(run("xattr", &args));
}

#[test]
fn install_and_remove_by_the_app_keep_its_bundle_valid_and_mark_nothing() {
    let bench = Bench::new();
    let bundle = bench.path("Trial é.app");
    let app = signed_bundle(&bundle);
    let (source, manifest) = bench.publish(READER, "1.0.0");
    mark(&source.join(manifest.program));
    let root = bench.folder().root().to_owned();
    assert!(verifies(&bundle));

    let installed = Command::new(&app)
        .arg("install")
        .arg(&root)
        .arg(bench.key_hex())
        .arg(&source)
        .status();
    assert!(installed.expect("app").success());

    assert!(verifies(&bundle), "after install");
    let program = host::check(&bench.folder(), &bench.key.verifying_key()).expect("check");
    assert!(!quarantined(&program));
    assert!(!quarantined(&bench.folder().record()));
    assert!(
        Command::new(&app)
            .arg("remove")
            .arg(&root)
            .status()
            .expect("app")
            .success()
    );
    assert!(verifies(&bundle), "after remove");
    assert!(!root.exists());
}

#[test]
fn a_folder_inside_the_bundle_would_break_its_signature() {
    let bench = Bench::new();
    let bundle = bench.path("Inside.app");
    let app = signed_bundle(&bundle);
    let (source, _) = bench.publish(READER, "1.0.0");
    let inside = bundle.join("Contents/Helpers");

    let installed = Command::new(app)
        .arg("install")
        .arg(inside)
        .arg(bench.key_hex())
        .arg(source)
        .status();

    assert!(installed.expect("app").success());
    assert!(!verifies(&bundle));
}
