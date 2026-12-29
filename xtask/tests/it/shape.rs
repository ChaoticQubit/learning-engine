use std::path::Path;
use std::process::{Command as Process, Output};

use xtask::{
    Command, Problem, Severity, SourceFile, allow_attribute, crate_length, facade, file_length,
    inline_tests, own_wildcard, refused_crate_name, refused_names, test_length,
};

use super::repository;

type Rule = fn(&SourceFile) -> Vec<Problem>;

fn parsed(path: &str, text: &str) -> SourceFile {
    SourceFile::parse(path, text).expect("the case is Rust")
}

fn long(path: &str, lines: usize) -> SourceFile {
    parsed(path, &"const _: () = ();\n".repeat(lines))
}

fn lines_of(rule: Rule, path: &str, text: &str) -> Vec<usize> {
    let problems = rule(&parsed(path, text));
    problems.iter().map(|problem| problem.line).collect()
}

fn assert_cases(rule: Rule, path: &str, cases: &[(&str, &[usize])]) {
    for (text, expected) in cases {
        assert_eq!(lines_of(rule, path, text), *expected, "{path}: {text}");
    }
}

fn severities(problems: &[Problem]) -> Vec<Severity> {
    problems.iter().map(|problem| problem.severity).collect()
}

#[test]
fn a_source_file_warns_over_300_lines_and_is_refused_over_400() {
    let cases: [(usize, &[Severity]); 4] = [
        (300, &[]),
        (301, &[Severity::Warning]),
        (400, &[Severity::Warning]),
        (401, &[Severity::Error]),
    ];
    for (lines, expected) in cases {
        let found = file_length(&long("a/src/b.rs", lines));
        assert_eq!(severities(&found), expected, "{lines} lines");
    }
}

#[test]
fn a_test_file_is_refused_over_500_lines_only() {
    assert!(test_length(&long("a/tests/b.rs", 500)).is_empty());
    let found = test_length(&long("a/tests/it/b.rs", 501));
    assert_eq!(severities(&found), [Severity::Error]);
    assert!(file_length(&long("a/tests/b.rs", 501)).is_empty());
    assert!(test_length(&long("a/src/b.rs", 501)).is_empty());
}

#[test]
fn a_crate_warns_over_5000_source_lines_without_counting_tests() {
    let mut files: Vec<_> = (0..20).map(|_| long("a/src/b.rs", 250)).collect();
    files.push(long("a/tests/c.rs", 100));
    assert!(crate_length("a/Cargo.toml", &files).is_empty());
    files.push(long("a/src/d.rs", 1));
    let found = crate_length("a/Cargo.toml", &files);
    assert_eq!(severities(&found), [Severity::Warning]);
    assert_eq!(found[0].path, "a/Cargo.toml");
}

#[test]
fn files_and_folders_with_empty_names_are_refused() {
    let cases = [
        ("a/src/utils.rs", vec!["a/src/utils.rs"]),
        ("a/src/util/b.rs", vec!["a/src/util"]),
        ("common/src/b.rs", vec!["common"]),
        ("a/helpers/b.rs", vec!["a/helpers"]),
        (
            "a/src/helper_functions.rs",
            vec!["a/src/helper_functions.rs"],
        ),
        ("a/src/misc.rs", vec!["a/src/misc.rs"]),
        ("a/src/lib.rs", vec![]),
        ("a/src/mod.rs", vec![]),
        ("helper/src/helper.rs", vec![]),
        ("a/src/utility.rs", vec![]),
    ];
    for (path, expected) in cases {
        let found: Vec<_> = refused_names(path).into_iter().map(|p| p.path).collect();
        assert_eq!(found, expected, "{path}");
    }
}

#[test]
fn a_crate_with_an_empty_name_is_refused() {
    let manifest = "crates/x/Cargo.toml";
    assert_eq!(refused_crate_name("utils", manifest).len(), 1);
    assert_eq!(refused_crate_name("helper-functions", manifest).len(), 1);
    assert!(refused_crate_name("helper", manifest).is_empty());
}

#[test]
fn a_facade_holds_only_declarations() {
    let cases: [(&str, &[usize]); 6] = [
        (
            "//! About.\n#![forbid(unsafe_code)]\nmod a;\npub mod b;\n",
            &[],
        ),
        (
            "#[cfg(unix)]\nuse a::B;\npub use c::D;\npub(crate) use e::F;\n",
            &[],
        ),
        ("mod a;\nfn b() {}\n", &[2]),
        ("struct A;\nconst B: u8 = 0;\n", &[1, 2]),
        ("mod a {}\n", &[1]),
        ("some!();\n", &[1]),
    ];
    for path in ["a/src/lib.rs", "a/src/b/mod.rs"] {
        assert_cases(facade, path, &cases);
    }
    assert_cases(facade, "a/src/b.rs", &[("fn b() {}", &[])]);
}

#[test]
fn tests_belong_under_a_tests_folder() {
    let cases: [(&str, &[usize]); 9] = [
        ("#[cfg(test)]\nmod a {}\n", &[1]),
        ("fn a() {}\n#[test]\nfn b() {}\n", &[2]),
        ("#[cfg(all(unix, test))]\nmod a {}\n", &[1]),
        ("#[tokio::test]\nasync fn a() {}\n", &[1]),
        ("mod a {\n    #![cfg(test)]\n}\n", &[2]),
        ("#[cfg(not(test))]\nfn a() {}\n", &[]),
        ("#[cfg(feature = \"test\")]\nfn a() {}\n", &[]),
        ("const A: &str = \"#[cfg(test)] #[test]\";\n", &[]),
        ("/// Write `#[test]` over it.\nfn a() {}\n", &[]),
    ];
    assert_cases(inline_tests, "a/src/b.rs", &cases);
    assert_cases(inline_tests, "a/tests/b.rs", &[("#[test]\nfn a() {}", &[])]);
}

#[test]
fn every_allow_attribute_is_refused() {
    let cases: [(&str, &[usize]); 8] = [
        ("#[allow(dead_code)]\nfn a() {}\n", &[1]),
        ("#![allow(dead_code, reason = \"x\")]\n", &[1]),
        ("fn a() {\n    #![allow(unused, reason = \"x\")]\n}\n", &[2]),
        ("struct A {\n    #[allow(dead_code)]\n    b: u8,\n}\n", &[2]),
        ("#[cfg_attr(unix, allow(unused))]\nfn a() {}\n", &[1]),
        ("#[expect(unused, reason = \"x\")]\nfn a() {}\n", &[]),
        ("const A: &str = \"#[allow(unused)]\";\n", &[]),
        ("/// Never `#[allow]` it.\nfn a() {}\n", &[]),
    ];
    assert_cases(allow_attribute, "a/src/b.rs", &cases);
    assert_cases(allow_attribute, "a/tests/b.rs", &[(cases[0].0, &[1])]);
}

#[test]
fn wildcards_of_workspace_crates_are_refused() {
    let members = ["my_core".to_owned()];
    let cases: [(&str, &[usize]); 10] = [
        ("use my_core::*;\n", &[1]),
        ("use my_core::a::b::*;\n", &[1]),
        ("pub use ::my_core::*;\n", &[1]),
        ("use my_core::{a, b::*};\n", &[1]),
        ("use {std::fmt, my_core::*};\n", &[1]),
        ("fn a() {\n    use my_core::*;\n}\n", &[2]),
        ("use my_core::A;\n", &[]),
        ("use outside::*;\nuse outside::my_core::*;\n", &[]),
        ("use super::*;\nuse crate::my_core::*;\n", &[]),
        ("const A: &str = \"use my_core::*;\";\n", &[]),
    ];
    for (text, expected) in cases {
        let found = own_wildcard(&parsed("a/src/b.rs", text), &members);
        let lines: Vec<_> = found.iter().map(|problem| problem.line).collect();
        assert_eq!(lines, expected, "{text}");
    }
}

#[test]
fn a_file_that_does_not_parse_is_a_problem_with_its_path_and_line() {
    let problem = SourceFile::parse("a/src/b.rs", "fn a() {}\nfn {\n")
        .err()
        .expect("the text is not Rust");
    assert_eq!((problem.path.as_str(), problem.line), ("a/src/b.rs", 2));
    let line = problem.to_string();
    assert!(line.starts_with("a/src/b.rs:2: parse: "), "{line}");
}

#[test]
fn parses_shape() {
    assert_eq!(Command::parse(Some("shape")), Ok(Command::Shape));
}

fn shape(root: &Path) -> (Option<i32>, String, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Process::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("shape")
        .current_dir(root)
        .output()
        .expect("the xtask binary starts");
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (status.code(), text(&stdout), text(&stderr))
}

#[test]
fn a_clean_repository_exits_0_with_one_line() {
    let root = repository(
        "clean",
        &[(".gitignore", b"skip/\n"), ("skip/utils.rs", b"")],
    );
    let (code, out, err) = shape(&root);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(out, "shape: ok, files: 1, warnings: 0\n");
}

#[test]
fn a_bad_file_exits_1_and_is_printed() {
    let files: [(&str, &[u8]); 3] = [
        ("src/utils.rs", b""),
        ("src/b.rs", b"fn {\n"),
        ("src/c.rs", b"use scratch::*;\n"),
    ];
    let root = repository("bad", &files);
    let (code, out, err) = shape(&root);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(out.contains("src/utils.rs:1: name: "), "{out}");
    assert!(out.contains("src/b.rs:1: parse: "), "{out}");
    assert!(out.contains("src/c.rs:1: own-wildcard: "), "{out}");
}

#[test]
fn an_unreadable_file_exits_2_and_is_named() {
    let root = repository("unreadable", &[("src/b.rs", b"\xff\xfe")]);
    let (code, out, err) = shape(&root);
    assert_eq!(code, Some(2), "{out}{err}");
    assert!(err.starts_with("shape: cannot check: src/b.rs: "), "{err}");
}
