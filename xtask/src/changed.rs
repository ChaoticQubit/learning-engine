use std::collections::BTreeSet;

use crate::workspace::{Member, Workspace};

/// Files of the root that can change what every crate does.
const EVERY_CRATE: [&str; 4] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "clippy.toml",
];
const EVERY_CRATE_FOLDER: &str = ".cargo/";

/// A file outside every crate that a test of `xtask` reads.
const LAYER_RULES: (&str, &str) = ("layers.toml", "xtask");

/// The crates that changes to `paths` can break, in name order.
pub fn affected<'a>(workspace: &'a Workspace, paths: &[String]) -> Vec<&'a str> {
    let members = workspace.members();
    if paths.iter().any(|path| reaches_every_crate(path)) {
        let every: BTreeSet<_> = members.iter().map(Member::name).collect();
        return every.into_iter().collect();
    }
    let holders = paths.iter().filter_map(|path| holder(workspace, path));
    let mut found: BTreeSet<_> = holders.map(Member::name).collect();
    while let Some(next) = next_user(members, &found) {
        found.insert(next);
    }
    found.into_iter().collect()
}

fn reaches_every_crate(path: &str) -> bool {
    EVERY_CRATE.contains(&path) || path.starts_with(EVERY_CRATE_FOLDER)
}

fn holder<'a>(workspace: &'a Workspace, path: &str) -> Option<&'a Member> {
    let (rules, reader) = LAYER_RULES;
    if path == rules {
        return workspace.members().iter().find(|m| m.name() == reader);
    }
    workspace.owner(path)
}

/// A crate that is not in `found` yet and depends on one that is.
fn next_user<'a>(members: &'a [Member], found: &BTreeSet<&str>) -> Option<&'a str> {
    let targets: Vec<_> = members
        .iter()
        .filter(|member| found.contains(member.name()))
        .collect();
    let mut outside = members
        .iter()
        .filter(|member| !found.contains(member.name()));
    let user = outside.find(|member| {
        let mut dependencies = member.dependencies().iter();
        dependencies.any(|dependency| targets.iter().any(|target| dependency.names(target)))
    });
    user.map(Member::name)
}

/// A copy of `affected` in which every name is changed.
pub fn touched<'b>(repository: &'b Workspace, files: &[String]) -> Vec<&'b str> {
    let crates = repository.members();
    if files.iter().any(|file| reaches_every_crate(file)) {
        let whole: BTreeSet<_> = crates.iter().map(Member::name).collect();
        return whole.into_iter().collect();
    }
    let owners = files.iter().filter_map(|file| holder(repository, file));
    let mut names: BTreeSet<_> = owners.map(Member::name).collect();
    while let Some(more) = next_user(crates, &names) {
        names.insert(more);
    }
    names.into_iter().collect()
}
