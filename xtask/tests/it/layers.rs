use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use super::{repository, text};

const RULES: &str = include_str!("../../../layers.toml");
const WORKSPACE: &str =
    "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\nexclude = [\"vendor\"]\n";

fn scratch(name: &str, rules: Option<&str>, crates: &[(&str, &str)]) -> PathBuf {
    let mut files = vec![("Cargo.toml".to_owned(), WORKSPACE.to_owned())];
    files.extend(rules.map(|rules| ("layers.toml".to_owned(), rules.to_owned())));
    for (member, dependencies) in crates {
        let package = format!("[package]\nname = \"{member}\"\nedition = \"2024\"\n");
        let manifest = format!("{package}{dependencies}");
        files.push((format!("crates/{member}/Cargo.toml"), manifest));
        files.push((format!("crates/{member}/src/lib.rs"), String::new()));
    }
    let files: Vec<_> = files
        .iter()
        .map(|(path, content)| (path.as_str(), content.as_bytes()))
        .collect();
    repository(name, &files)
}

fn layers(dir: &Path) -> (Option<i32>, String, String) {
    let output = Process::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("layers")
        .current_dir(dir)
        .output()
        .expect("the xtask binary starts");
    let code = output.status.code();
    (code, text(&output.stdout), text(&output.stderr))
}

fn assert_allowed(name: &str, crates: &[(&str, &str)]) {
    let (code, out, error) = layers(&scratch(name, Some(RULES), crates));
    assert_eq!(
        out,
        format!("layers: ok, crates: {}\n", crates.len()),
        "{error}"
    );
    assert_eq!(code, Some(0));
}

fn assert_refused(name: &str, rules: &str, crates: &[(&str, &str)], expected: &[&str]) {
    let (code, out, error) = layers(&scratch(name, Some(rules), crates));
    assert_eq!(out.lines().collect::<Vec<_>>(), expected, "{error}");
    assert_eq!(code, Some(1));
}

fn assert_unable(name: &str, rules: Option<&str>, reason: &str) {
    let (code, out, error) = layers(&scratch(name, rules, &[("text", "")]));
    assert!(
        error.starts_with("layers: cannot check: layers.toml: "),
        "{error}"
    );
    assert!(error.contains(reason), "{error}");
    assert!(out.is_empty(), "{out}");
    assert_eq!(code, Some(2));
}

#[test]
fn a_crate_in_no_group_is_refused() {
    assert_refused(
        "layers-unknown",
        RULES,
        &[("stray", "")],
        &["crates/stray/Cargo.toml:1: layer-unknown: `stray` is in no group of layers.toml"],
    );
}

#[test]
fn a_crate_in_two_groups_is_refused() {
    let rules = "[group.one]\ncrates = [\"feature-a\"]\n[group.two]\ncrates = [\"feature-*\"]\n";
    assert_refused(
        "layers-two-groups",
        rules,
        &[("feature-a", "")],
        &[
            "crates/feature-a/Cargo.toml:1: layer-unknown: `feature-a` is in more than one group: one, two",
        ],
    );
}

#[test]
fn a_crate_may_use_the_groups_its_group_lists() {
    let feature =
        "[dependencies]\ncontract.path = '../contract'\ngateway-a.path = '../gateway-a'\n";
    let api = "[dependencies]\nengine.path = '../engine'\n";
    assert_allowed(
        "layers-use-allowed",
        &[
            ("contract", ""),
            ("gateway-a", ""),
            ("feature-a", feature),
            ("engine", ""),
            ("api", api),
        ],
    );
}

#[test]
fn a_group_uses_neither_itself_nor_a_group_it_does_not_list() {
    let feature = "[dependencies]\nfeature-b.path = '../feature-b'\n";
    let gateway = "[dependencies]\ngateway-b.path = '../gateway-b'\n";
    let ui = "[dependencies]\nengine.path = '../engine'\n";
    let crates = [
        ("feature-a", feature),
        ("feature-b", ""),
        ("gateway-a", gateway),
        ("gateway-b", ""),
        ("engine", ""),
        ("ui", ui),
    ];
    assert_refused(
        "layers-use-refused",
        RULES,
        &crates,
        &[
            "crates/feature-a/Cargo.toml:1: layer-use: `feature-a` of group `feature` may not use `feature-b` of group `feature`",
            "crates/gateway-a/Cargo.toml:1: layer-use: `gateway-a` of group `gateway` may not use `gateway-b` of group `gateway`",
            "crates/ui/Cargo.toml:1: layer-use: `ui` of group `ui` may not use `engine` of group `engine`",
        ],
    );
}

#[test]
fn a_dev_dependency_may_also_use_what_dev_may_use_lists() {
    let dev = "[dev-dependencies]\ntestkit.path = '../testkit'\n";
    assert_allowed("layers-dev", &[("testkit", ""), ("feature-a", dev)]);
}

#[test]
fn normal_and_build_dependencies_may_not_use_what_only_dev_may() {
    let normal = "[dependencies]\ntestkit.path = '../testkit'\n";
    let build = "[build-dependencies]\ntestkit.path = '../testkit'\n";
    assert_refused(
        "layers-not-dev",
        RULES,
        &[("testkit", ""), ("feature-a", normal), ("feature-b", build)],
        &[
            "crates/feature-a/Cargo.toml:1: layer-use: `feature-a` of group `feature` may not use `testkit` of group `testkit`",
            "crates/feature-b/Cargo.toml:1: layer-use: `feature-b` of group `feature` may not use `testkit` of group `testkit`",
        ],
    );
}

#[test]
fn renamed_optional_and_target_dependencies_are_judged_by_their_real_name() {
    let renamed =
        "[dependencies]\nx = { package = \"engine\", path = \"../engine\", optional = true }\n";
    let target = "[target.'cfg(windows)'.dependencies]\nengine.path = '../engine'\n";
    assert_refused(
        "layers-renamed",
        RULES,
        &[("engine", ""), ("ui", renamed), ("text", target)],
        &[
            "crates/text/Cargo.toml:1: layer-use: `text` of group `text` may not use `engine` of group `engine`",
            "crates/ui/Cargo.toml:1: layer-use: `ui` of group `ui` may not use `engine` of group `engine`",
        ],
    );
}

#[test]
fn an_outside_library_with_the_name_of_a_crate_is_not_that_crate() {
    let ui = "[dependencies]\nengine = '1'\n";
    assert_allowed("layers-same-name", &[("engine", ""), ("ui", ui)]);
}

#[test]
fn outside_libraries_are_limited_to_the_listed_ones() {
    let contract =
        "[dependencies]\nserde = '1'\nuuid = '1'\n[dev-dependencies]\nserde_json = '1'\n";
    let text = "[dependencies]\nregex = '1'\n";
    assert_allowed(
        "layers-outside-allowed",
        &[("contract", contract), ("text", text)],
    );
}

#[test]
fn an_outside_library_that_is_not_listed_is_refused() {
    let registry = "[dependencies]\nserde = '1'\n[build-dependencies]\ncc = '1'\n";
    let gateway = "[dependencies]\nasync-trait = '1'\nserde = '1'\nrenamed = { package = 'tokio', version = '1' }\n";
    assert_refused(
        "layers-outside-refused",
        RULES,
        &[("registry", registry), ("gateway-a", gateway)],
        &[
            "crates/gateway-a/Cargo.toml:1: layer-outside: group `gateway` may not use the outside library `tokio`",
            "crates/registry/Cargo.toml:1: layer-outside: group `registry` may not use the outside library `cc`",
            "crates/registry/Cargo.toml:1: layer-outside: group `registry` may not use the outside library `serde`",
        ],
    );
}

#[test]
fn a_library_with_one_owner_is_allowed_there() {
    let owner = "[dependencies]\nreqwest = '1'\n";
    assert_allowed("layers-only-allowed", &[("model-http", owner)]);
}

#[test]
fn a_library_with_one_owner_is_refused_elsewhere_in_every_kind_of_dependency() {
    let engine = "[dependencies]\nreqwest = '1'\n[dev-dependencies]\nrusqlite = '1'\n";
    assert_refused(
        "layers-only-refused",
        RULES,
        &[("engine", engine)],
        &[
            "crates/engine/Cargo.toml:1: layer-only: only `model-http` may use `reqwest`",
            "crates/engine/Cargo.toml:1: layer-only: only `store-sqlite` may use `rusqlite`",
        ],
    );
}

#[test]
fn a_missing_or_broken_file_exits_2() {
    assert_unable("layers-missing", None, "not found");
    assert_unable("layers-not-toml", Some("[group"), "TOML parse error");
}

#[test]
fn an_unknown_key_exits_2() {
    let top = "[group.text]\ncrates = [\"text\"]\n[extra]\n";
    assert_unable("layers-top-key", Some(top), "unknown field `extra`");
    let inner = "[group.text]\ncrates = [\"text\"]\nmay_uses = []\n";
    assert_unable("layers-group-key", Some(inner), "unknown field `may_uses`");
}

#[test]
fn a_group_that_does_not_exist_exits_2() {
    let reason = "group `text` lists `nothing`, which is not a group";
    let may = "[group.text]\ncrates = [\"text\"]\nmay_use = [\"nothing\"]\n";
    assert_unable("layers-no-group", Some(may), reason);
    let dev = "[group.text]\ncrates = [\"text\"]\ndev_may_use = [\"nothing\"]\n";
    assert_unable("layers-no-dev-group", Some(dev), reason);
}

#[test]
fn an_owner_in_no_group_exits_2() {
    let rules = "[group.text]\ncrates = [\"text\"]\n[only]\nregex = \"txet\"\n";
    let reason = "`regex` belongs to `txet`, which is in no group";
    assert_unable("layers-no-owner", Some(rules), reason);
}

#[test]
fn a_folder_outside_the_workspace_is_refused_in_every_kind_of_dependency() {
    let normal = "[dependencies]\nengine.path = '../../vendor/engine'\n";
    let dev = "[dev-dependencies]\nengine.path = '../../vendor/engine'\n";
    let root = scratch("layers-path", Some(RULES), &[("ui", normal), ("text", dev)]);
    let vendor = root.join("vendor/engine");
    fs::create_dir_all(vendor.join("src")).expect("the folder is made");
    let manifest = "[package]\nname = \"engine\"\n";
    fs::write(vendor.join("Cargo.toml"), manifest).expect("the manifest is written");
    fs::write(vendor.join("src/lib.rs"), "").expect("the source is written");
    let (code, out, error) = layers(&root);
    let expected = [
        "crates/text/Cargo.toml:1: layer-path: `engine` is a folder outside the workspace",
        "crates/ui/Cargo.toml:1: layer-path: `engine` is a folder outside the workspace",
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), expected, "{error}");
    assert_eq!(code, Some(1));
}

#[test]
fn the_real_workspace_keeps_the_real_rules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (code, out, error) = layers(&root);
    assert_eq!(code, Some(0), "{out}{error}");
    assert!(out.starts_with("layers: ok, crates: "), "{out}");
}
