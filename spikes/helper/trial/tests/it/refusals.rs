use std::fs;
use std::path::Path;

use gate::{PageReader, ReadError};
use host::{InstallError, Manifest, system};

use crate::bench::{Bench, PATIENT, READER};

fn flip_a_byte(file: &Path, at: usize) {
    let mut bytes = fs::read(file).expect("read");
    bytes[at] ^= 1;
    fs::write(file, bytes).expect("write");
}

fn still_version_one(bench: &Bench) {
    let now = host::installed(&bench.folder(), &bench.key.verifying_key()).expect("record");
    assert_eq!(now.expect("installed").version, "1.0.0");
    let words = bench
        .remote(PATIENT)
        .read(&bench.page("p.txt"))
        .expect("still runs");
    assert_eq!(words.len(), 3);
}

/// Publishes version 2, lets the case spoil it and returns why it was refused.
fn refused(spoil: impl FnOnce(&Bench, &Path, Manifest)) -> InstallError {
    let bench = Bench::new();
    bench.installed_program(READER);
    let (source, manifest) = bench.publish(READER, "2.0.0");
    spoil(&bench, &source, manifest);
    let why = bench.install_from(&source).expect_err("must be refused");
    still_version_one(&bench);
    why
}

#[test]
fn one_changed_byte_in_the_program_is_refused() {
    let why = refused(|_, source, manifest| flip_a_byte(&source.join(manifest.program), 100));
    assert!(matches!(why, InstallError::WrongHash), "{why}");
}

#[test]
fn a_longer_program_is_refused_for_its_size() {
    let why = refused(|_, source, manifest| {
        let file = source.join(manifest.program);
        let mut bytes = fs::read(&file).expect("read");
        bytes.push(0);
        fs::write(file, bytes).expect("write");
    });
    assert!(matches!(why, InstallError::WrongSize), "{why}");
}

#[test]
fn one_changed_byte_in_the_manifest_or_signature_is_refused() {
    for (file, at) in [
        ("manifest.json", 15),
        ("manifest.sig", 0),
        ("manifest.sig", 63),
    ] {
        let why = refused(|_, source, _| flip_a_byte(&source.join(file), at));
        assert!(
            matches!(why, InstallError::BadSignature),
            "{file} {at}: {why}"
        );
    }
}

#[test]
fn a_manifest_signed_by_another_key_is_refused() {
    let why = refused(|_, source, manifest| {
        trial::sign(source, &manifest, &trial::signing_key(8)).expect("sign");
    });
    assert!(matches!(why, InstallError::BadSignature), "{why}");
}

#[test]
fn a_program_for_another_system_is_refused() {
    let why = refused(|bench, source, mut manifest| {
        manifest.system = format!("not-{}", system());
        trial::sign(source, &manifest, &bench.key).expect("sign");
    });
    assert!(matches!(why, InstallError::OtherSystem), "{why}");
}

#[test]
fn an_older_version_is_refused_by_its_numbers() {
    let bench = Bench::new();
    let (ten, _) = bench.publish(READER, "10.0.0");
    let (nine, _) = bench.publish(READER, "9.0.0");
    bench.install_from(&ten).expect("install 10");

    let why = bench.install_from(&nine).expect_err("older");

    assert!(matches!(why, InstallError::Older), "{why}");
    bench
        .install_from(&ten)
        .expect("the same version may be installed again");
}

#[test]
fn remove_forgets_the_version_so_an_older_one_installs_again() {
    let bench = Bench::new();
    let (ten, _) = bench.publish(READER, "10.0.0");
    let (nine, _) = bench.publish(READER, "9.0.0");
    bench.install_from(&ten).expect("install 10");
    host::remove(&bench.folder()).expect("remove");

    bench.install_from(&nine).expect("nothing remembers 10");
}

#[test]
fn a_program_name_that_leads_outside_the_folder_is_refused() {
    let names = [
        "../out",
        "..",
        ".",
        "",
        "a/b",
        "a\\b",
        "/etc/x",
        "C:x",
        "trailing.",
        "trailing ",
    ];
    for name in names {
        let why = refused(|bench, source, mut manifest| {
            manifest.program = name.to_owned();
            trial::sign(source, &manifest, &bench.key).expect("sign");
        });
        assert!(matches!(why, InstallError::UnsafeName), "{name:?}: {why}");
    }
}

#[test]
fn a_changed_installed_program_is_not_started() {
    let bench = Bench::new();
    bench.installed_program(READER);
    let key = bench.key.verifying_key();
    let program = host::check(&bench.folder(), &key).expect("check");
    flip_a_byte(&program, 100);

    let why = bench.remote(PATIENT).read(&bench.page("p.txt"));

    assert!(matches!(why, Err(ReadError::NotStarted(_))), "{why:?}");
}

#[test]
fn a_changed_record_is_not_trusted() {
    let bench = Bench::new();
    bench.installed_program(READER);
    flip_a_byte(&bench.folder().record(), 80);

    let why = bench.remote(PATIENT).read(&bench.page("p.txt"));

    assert!(matches!(why, Err(ReadError::NotStarted(_))), "{why:?}");
}

#[test]
fn a_newer_version_replaces_the_old_program() {
    let bench = Bench::new();
    bench.installed_program(READER);
    let (source, _) = bench.publish(crate::bench::FAULTY, "1.1.0");

    bench.install_from(&source).expect("newer");

    let programs = fs::read_dir(bench.folder().programs())
        .expect("programs")
        .count();
    assert_eq!(programs, 1);
}
