use std::path::Path;

use crate::problem::Problem;
use crate::workspace::{Dependency, Member, Unable, Workspace};

use super::rules::{Group, Rules};

const FILE: &str = "layers.toml";

/// A group and its name.
type Named<'a> = (&'a str, &'a Group);

/// Everything the check found.
pub(crate) struct Layers {
    pub(crate) problems: Vec<Problem>,
    pub(crate) crates: usize,
}

/// Checks the dependencies of the workspace that holds `dir`.
pub(crate) fn check(dir: &Path) -> Result<Layers, Unable> {
    let workspace = Workspace::of(dir)?;
    let unable = |reason: String| Unable::new(format!("{FILE}: {reason}"));
    let text = workspace.read(FILE)?;
    let text = text.ok_or_else(|| unable("not found".to_owned()))?;
    let rules = Rules::parse(&text).map_err(unable)?;
    let members = workspace.members();
    let mut problems: Vec<_> = members
        .iter()
        .flat_map(|member| member_problems(&rules, members, member))
        .collect();
    problems.sort();
    problems.dedup();
    Ok(Layers {
        problems,
        crates: members.len(),
    })
}

fn member_problems(rules: &Rules, members: &[Member], member: &Member) -> Vec<Problem> {
    let groups = rules.groups_of(member.name());
    let (group, unknown) = match groups[..] {
        [group] => (Some(group), None),
        _ => (None, Some(unknown(member, &groups))),
    };
    let mut problems: Vec<_> = unknown.into_iter().collect();
    for dependency in member.dependencies() {
        let dir = dependency.dir.as_deref();
        match members.iter().find(|target| dir == Some(target.dir())) {
            Some(target) => {
                let found =
                    group.and_then(|from| use_problem(rules, member, from, target, dependency.dev));
                problems.extend(found);
            }
            None if dir.is_some() => problems.push(path_problem(member, dependency)),
            None => problems.extend(outside_problems(rules, member, group, dependency)),
        }
    }
    problems
}

fn unknown(member: &Member, groups: &[Named<'_>]) -> Problem {
    let name = member.name();
    let labels: Vec<_> = groups.iter().map(|(label, _)| *label).collect();
    let message = if labels.is_empty() {
        format!("`{name}` is in no group of {FILE}")
    } else {
        format!("`{name}` is in more than one group: {}", labels.join(", "))
    };
    problem("layer-unknown", member, message)
}

fn use_problem(
    rules: &Rules,
    member: &Member,
    (from, group): Named<'_>,
    target: &Member,
    dev: bool,
) -> Option<Problem> {
    let [(to, _)] = rules.groups_of(target.name())[..] else {
        return None;
    };
    if group.may_use(to, dev) {
        return None;
    }
    let (name, used) = (member.name(), target.name());
    let message = format!("`{name}` of group `{from}` may not use `{used}` of group `{to}`");
    Some(problem("layer-use", member, message))
}

/// A crate that no rule covers, because it is not part of the workspace.
fn path_problem(member: &Member, dependency: &Dependency) -> Problem {
    let message = format!("`{}` is a folder outside the workspace", dependency.name);
    problem("layer-path", member, message)
}

fn outside_problems(
    rules: &Rules,
    member: &Member,
    group: Option<Named<'_>>,
    dependency: &Dependency,
) -> Vec<Problem> {
    let library = dependency.name.as_str();
    let owner = rules.only.get(library);
    let only = owner.filter(|owner| *owner != member.name()).map(|owner| {
        let message = format!("only `{owner}` may use `{library}`");
        problem("layer-only", member, message)
    });
    let refused = group.filter(|(_, group)| !dependency.dev && !group.may_take(library));
    let outside = refused.map(|(label, _)| {
        let message = format!("group `{label}` may not use the outside library `{library}`");
        problem("layer-outside", member, message)
    });
    only.into_iter().chain(outside).collect()
}

fn problem(rule: &'static str, member: &Member, message: String) -> Problem {
    Problem::error(rule, &member.manifest(), 1, message)
}
