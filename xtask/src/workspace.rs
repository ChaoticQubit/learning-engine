use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use serde_json::Value;

use crate::program::{cargo, git, output};

const UPSTREAM: &str = "origin/develop";
const LIBRARY_KINDS: [&str; 6] = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];

/// What stopped the workspace from being read.
#[derive(Debug)]
pub struct Unable(String);

impl fmt::Display for Unable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot check: {}", self.0)
    }
}

impl Unable {
    pub(crate) fn new(reason: String) -> Self {
        Self(reason)
    }
}

/// One entry of a dependency table, under the real name of its package.
pub(crate) struct Dependency {
    pub(crate) name: String,
    /// The folder from the root, for a dependency that is given by path.
    pub(crate) dir: Option<String>,
    pub(crate) dev: bool,
}

impl Dependency {
    /// Whether this entry is the workspace crate `member`.
    pub(crate) fn names(&self, member: &Member) -> bool {
        self.dir.as_deref() == Some(member.dir())
    }

    fn read(dependency: &Value, root: &Path) -> Option<Self> {
        let path = dependency["path"].as_str();
        Some(Self {
            name: dependency["name"].as_str()?.to_owned(),
            dir: path.map(|path| from_root(Path::new(path), root)),
            dev: dependency["kind"].as_str() == Some("dev"),
        })
    }
}

fn from_root(folder: &Path, root: &Path) -> String {
    let folder = folder.strip_prefix(root).unwrap_or(folder);
    folder.to_string_lossy().replace('\\', "/")
}

/// A crate of the workspace, with its folder as a path from the root.
pub struct Member {
    name: String,
    library_names: Vec<String>,
    dir: String,
    dependencies: Vec<Dependency>,
}

impl Member {
    fn read(package: &Value, root: &Path) -> Option<Self> {
        let name = package["name"].as_str()?.to_owned();
        let folder = Path::new(package["manifest_path"].as_str()?).parent()?;
        let targets = package["targets"].as_array()?;
        let libraries = targets.iter().filter(|target| is_library(target));
        let library_names = libraries
            .filter_map(|target| target["name"].as_str())
            .map(str::to_owned)
            .collect();
        let dependencies = package["dependencies"].as_array()?;
        let dependencies = dependencies
            .iter()
            .map(|dependency| Dependency::read(dependency, root))
            .collect::<Option<_>>()?;
        Some(Self {
            name,
            library_names,
            dir: from_root(folder, root),
            dependencies,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn library_names(&self) -> &[String] {
        &self.library_names
    }

    /// The folder of the crate from the root, empty for the root itself.
    pub fn dir(&self) -> &str {
        &self.dir
    }

    pub(crate) fn dependencies(&self) -> &[Dependency] {
        &self.dependencies
    }

    /// The path of the crate's `Cargo.toml` from the root.
    pub fn manifest(&self) -> String {
        match self.dir.as_str() {
            "" => "Cargo.toml".to_owned(),
            dir => format!("{dir}/Cargo.toml"),
        }
    }

    fn holds(&self, path: &str) -> bool {
        let rest = path.strip_prefix(&self.dir);
        self.dir.is_empty() || rest.is_some_and(|rest| rest.starts_with('/'))
    }
}

fn is_library(target: &Value) -> bool {
    let kinds = target["kind"].as_array().into_iter().flatten();
    kinds
        .filter_map(Value::as_str)
        .any(|kind| LIBRARY_KINDS.contains(&kind))
}

/// The root folder and the crates that `cargo metadata` reports.
pub struct Workspace {
    root: PathBuf,
    members: Vec<Member>,
}

impl Workspace {
    /// Reads the workspace that holds `dir`.
    pub fn of(dir: &Path) -> Result<Self, Unable> {
        let mut metadata = cargo(dir);
        metadata.args(["metadata", "--no-deps", "--format-version", "1"]);
        let json = output(&mut metadata, "cargo metadata")?;
        let value: Value = serde_json::from_slice(&json)
            .map_err(|error| Unable(format!("cargo metadata: {error}")))?;
        Self::from_metadata(&value)
            .ok_or_else(|| Unable("cargo metadata: unexpected output".to_owned()))
    }

    fn from_metadata(metadata: &Value) -> Option<Self> {
        let root = PathBuf::from(metadata["workspace_root"].as_str()?);
        let packages = metadata["packages"].as_array()?;
        let members = packages
            .iter()
            .map(|package| Member::read(package, &root))
            .collect::<Option<_>>()?;
        Some(Self { root, members })
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// The names a `use` path can start with to reach a crate of the workspace.
    pub fn crate_names(&self) -> Vec<String> {
        self.members
            .iter()
            .flat_map(|member| member.library_names.iter().chain([&member.name]))
            .map(|name| name.replace('-', "_"))
            .collect()
    }

    /// The member with the deepest folder that holds `path`.
    pub fn owner(&self, path: &str) -> Option<&Member> {
        let holders = self.members.iter().filter(|member| member.holds(path));
        holders.max_by_key(|member| member.dir.len())
    }

    /// Lists what differs from the merge base with `origin/develop`, committed
    /// or not, and the files that Git would add. A rename lists both paths.
    pub fn changed_files(&self) -> Result<Vec<String>, Unable> {
        let base = self.merge_base()?;
        let difference = ["diff", "--name-only", "-z", "--no-renames", "--relative"];
        let compared: [&[&str]; 3] = [&[&base, "HEAD"], &["--cached"], &[]];
        let mut paths = self.untracked_and(&[])?;
        for ends in compared {
            paths.extend(self.listed(&[&difference[..], ends].concat())?);
        }
        paths.sort();
        paths.dedup();
        Ok(paths)
    }

    /// Lists the Rust files that Git tracks or would add.
    pub fn rust_files(&self) -> Result<Vec<String>, Unable> {
        let mut paths = self.untracked_and(&["--cached"])?;
        paths.retain(|path| path.ends_with(".rs"));
        paths.sort();
        paths.dedup();
        Ok(paths)
    }

    fn merge_base(&self) -> Result<String, Unable> {
        let reference = format!("refs/remotes/{UPSTREAM}");
        let mut verify = git(&self.root);
        verify.args(["rev-parse", "--verify", "--quiet", &reference]);
        let found = verify.output();
        if found.is_ok_and(|found| found.status.code() == Some(1)) {
            let missing = format!("{UPSTREAM} does not exist, run `git fetch origin`");
            return Err(Unable(missing));
        }
        let mut merge_base = git(&self.root);
        merge_base.args(["merge-base", "HEAD", &reference]);
        let base = output(&mut merge_base, "git merge-base with origin/develop")?;
        Ok(String::from_utf8_lossy(&base).trim().to_owned())
    }

    fn untracked_and(&self, more: &[&str]) -> Result<Vec<String>, Unable> {
        let others = ["ls-files", "-z", "--others", "--exclude-standard"];
        self.listed(&[&others[..], more].concat())
    }

    /// The paths that a Git command prints, each ended by a zero byte.
    fn listed(&self, args: &[&str]) -> Result<Vec<String>, Unable> {
        let mut command = git(&self.root);
        command.args(args);
        let listed = output(&mut command, &format!("git {}", args[0]))?;
        let paths = String::from_utf8_lossy(&listed);
        let paths = paths.split('\0').filter(|path| !path.is_empty());
        Ok(paths.map(str::to_owned).collect())
    }

    /// Reads a listed file, or nothing when it was deleted and Git still lists it.
    pub fn read(&self, path: &str) -> Result<Option<String>, Unable> {
        match fs::read_to_string(self.root.join(path)) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(Unable(format!("{path}: {error}"))),
        }
    }
}
