use std::process::Command;

use gate::PageReader;

use crate::bench::{APP, Bench, PATIENT, READER};

#[test]
fn the_installed_program_answers_like_the_linked_reader_and_remove_leaves_nothing() {
    let bench = Bench::new();
    bench.installed_program(READER);
    let page = bench.page("säge page.txt");
    let remote: Box<dyn PageReader> = Box::new(bench.remote(PATIENT));
    let linked: Box<dyn PageReader> = Box::new(reader::FixedReader);

    let from_program = app::report(remote.as_ref(), &page).expect("remote");
    let from_link = app::report(linked.as_ref(), &page).expect("linked");

    assert_eq!(from_program, from_link);
    assert_eq!(
        from_program,
        "one 0,0 30x16\ntwo 40,0 30x16\nthree 0,20 50x16\n"
    );
    drop(remote);
    host::remove(&bench.folder()).expect("remove");
    assert!(!bench.folder().root().exists());
}

#[test]
fn a_page_the_reader_refuses_is_the_same_error_through_the_program() {
    let bench = Bench::new();
    bench.installed_program(READER);
    let missing = bench.path("not there.txt");

    let through_program = bench.remote(PATIENT).read(&missing);

    assert_eq!(through_program, reader::FixedReader.read(&missing));
    assert!(through_program.is_err());
}

#[test]
fn the_app_prints_the_same_text_linked_and_remote() {
    let bench = Bench::new();
    bench.installed_program(READER);
    let page = bench.page("page é.txt");
    let root = bench.folder().root().to_owned();

    let linked = Command::new(APP)
        .arg("linked")
        .arg(&page)
        .output()
        .expect("app");
    let remote = Command::new(APP)
        .arg("remote")
        .arg(root)
        .arg(bench.key_hex())
        .arg(&page)
        .output()
        .expect("app");

    assert!(linked.status.success() && remote.status.success());
    assert!(!linked.stdout.is_empty());
    assert_eq!(linked.stdout, remote.stdout);
}
