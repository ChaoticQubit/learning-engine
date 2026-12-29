use std::collections::BTreeMap;

use serde::Deserialize;

/// What `layers.toml` allows.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rules {
    group: BTreeMap<String, Group>,
    /// An outside library and the one crate that may depend on it.
    #[serde(default)]
    pub(super) only: BTreeMap<String, String>,
}

/// Crates that share what they may depend on.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Group {
    crates: Vec<String>,
    #[serde(default)]
    may_use: Vec<String>,
    #[serde(default)]
    dev_may_use: Vec<String>,
    outside: Option<Vec<String>>,
}

impl Rules {
    pub(super) fn parse(text: &str) -> Result<Self, String> {
        let rules: Self = toml::from_str(text).map_err(|error| error.to_string())?;
        for (name, group) in &rules.group {
            let mut listed = group.may_use.iter().chain(&group.dev_may_use);
            if let Some(missing) = listed.find(|used| !rules.group.contains_key(*used)) {
                return Err(format!(
                    "group `{name}` lists `{missing}`, which is not a group"
                ));
            }
        }
        let mut owners = rules.only.iter();
        if let Some((library, owner)) = owners.find(|(_, owner)| rules.groups_of(owner).is_empty())
        {
            return Err(format!(
                "`{library}` belongs to `{owner}`, which is in no group"
            ));
        }
        Ok(rules)
    }

    /// Every group that claims the crate, which is one when the file is right.
    pub(super) fn groups_of(&self, name: &str) -> Vec<(&str, &Group)> {
        let groups = self.group.iter();
        groups
            .filter(|(_, group)| group.claims(name))
            .map(|(label, group)| (label.as_str(), group))
            .collect()
    }
}

impl Group {
    fn claims(&self, name: &str) -> bool {
        self.crates
            .iter()
            .any(|entry| match entry.strip_suffix('*') {
                Some(prefix) => name.starts_with(prefix),
                None => name == entry,
            })
    }

    pub(super) fn may_use(&self, group: &str, dev: bool) -> bool {
        let listed = |groups: &[String]| groups.iter().any(|used| used == group);
        listed(&self.may_use) || (dev && listed(&self.dev_may_use))
    }

    /// Whether a normal or build dependency may be this library from outside.
    pub(super) fn may_take(&self, library: &str) -> bool {
        let outside = self.outside.as_ref();
        outside.is_none_or(|outside| outside.iter().any(|listed| listed == library))
    }
}
