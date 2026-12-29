use std::mem;

use proc_macro2::{Ident, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Item, ItemMod, ItemUse, Meta, UseTree};

use super::problem::Problem;
use super::source::SourceFile;

const FACADE_FILES: [&str; 2] = ["lib.rs", "mod.rs"];

/// Refuses code in a `lib.rs` or `mod.rs`.
pub fn facade(file: &SourceFile) -> Vec<Problem> {
    if !FACADE_FILES.contains(&file.file_name()) {
        return Vec::new();
    }
    let code = file.ast().items.iter().filter(|item| !declares(item));
    let lines = code.map(|item| item.span().start().line);
    problems(
        "facade",
        file,
        lines,
        "only `mod` and `use` belong in this file",
    )
}

/// Refuses tests outside a `tests` folder.
pub fn inline_tests(file: &SourceFile) -> Vec<Problem> {
    if file.in_tests() {
        return Vec::new();
    }
    let attributes = Found::in_file(file).attributes.into_iter();
    let lines = attributes.filter_map(|(line, meta)| is_test(&meta).then_some(line));
    problems("inline-tests", file, lines, "tests belong under `tests/`")
}

/// Refuses every `allow` attribute.
pub fn allow_attribute(file: &SourceFile) -> Vec<Problem> {
    let attributes = Found::in_file(file).attributes.into_iter();
    let lines = attributes.filter_map(|(line, meta)| meta.path().is_ident("allow").then_some(line));
    problems("allow", file, lines, "use `expect` with a reason")
}

/// Refuses a wildcard import of a crate named in `members`.
pub fn own_wildcard(file: &SourceFile, members: &[String]) -> Vec<Problem> {
    let mut globs = Vec::new();
    for item in Found::in_file(file).uses {
        collect_globs(&item.tree, None, &mut globs);
    }
    let own = globs
        .into_iter()
        .filter(|(_, root)| members.iter().any(|member| *root == member));
    let lines = own.map(|(line, _)| line);
    problems(
        "own-wildcard",
        file,
        lines,
        "name what you import from a workspace crate",
    )
}

fn problems(
    rule: &'static str,
    file: &SourceFile,
    lines: impl Iterator<Item = usize>,
    message: &str,
) -> Vec<Problem> {
    lines
        .map(|line| Problem::error(rule, file.path(), line, message.to_owned()))
        .collect()
}

fn declares(item: &Item) -> bool {
    matches!(
        item,
        Item::Use(_) | Item::Mod(ItemMod { content: None, .. })
    )
}

/// The attributes and `use` items at any depth of a file.
#[derive(Default)]
struct Found<'ast> {
    attributes: Vec<(usize, Meta)>,
    uses: Vec<&'ast ItemUse>,
}

impl<'ast> Found<'ast> {
    fn in_file(file: &'ast SourceFile) -> Self {
        let mut found = Self::default();
        found.visit_file(file.ast());
        found
    }

    /// Records `meta` and whatever a `cfg_attr` would turn it into.
    fn record(&mut self, line: usize, meta: Meta) {
        if let Meta::List(list) = &meta
            && list.path.is_ident("cfg_attr")
        {
            for inner in conditional(list.tokens.clone()) {
                self.record(line, inner);
            }
        }
        self.attributes.push((line, meta));
    }
}

impl<'ast> Visit<'ast> for Found<'ast> {
    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        let line = attribute.pound_token.span.start().line;
        self.record(line, attribute.meta.clone());
    }

    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        self.uses.push(item);
        visit::visit_item_use(self, item);
    }
}

/// The attributes listed after the condition of a `cfg_attr`.
fn conditional(tokens: TokenStream) -> impl Iterator<Item = Meta> {
    let comma =
        |token: &TokenTree| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ',');
    let tokens: Vec<_> = tokens.into_iter().collect();
    let parts: Vec<TokenStream> = tokens
        .split(comma)
        .map(|part| part.iter().cloned().collect())
        .collect();
    parts
        .into_iter()
        .skip(1)
        .filter_map(|part| syn::parse2(part).ok())
}

fn is_test(meta: &Meta) -> bool {
    let last = meta.path().segments.last();
    if last.is_some_and(|segment| segment.ident == "test") {
        return true;
    }
    match meta {
        Meta::List(list) if list.path.is_ident("cfg") => needs_test(list.tokens.clone()),
        _ => false,
    }
}

/// True when a condition names `test` outside a `not`.
fn needs_test(condition: TokenStream) -> bool {
    let mut negated = false;
    condition.into_iter().any(|token| match token {
        TokenTree::Ident(ident) => {
            negated = ident == "not";
            ident == "test"
        }
        TokenTree::Group(group) => !mem::take(&mut negated) && needs_test(group.stream()),
        _ => false,
    })
}

/// Records each `*` under `tree` with its line and the first name of its path.
fn collect_globs<'ast>(
    tree: &'ast UseTree,
    root: Option<&'ast Ident>,
    globs: &mut Vec<(usize, &'ast Ident)>,
) {
    match tree {
        UseTree::Path(path) => collect_globs(&path.tree, root.or(Some(&path.ident)), globs),
        UseTree::Group(group) => {
            for branch in &group.items {
                collect_globs(branch, root, globs);
            }
        }
        UseTree::Glob(glob) => {
            globs.extend(root.map(|root| (glob.star_token.span.start().line, root)));
        }
        UseTree::Name(_) | UseTree::Rename(_) => {}
    }
}
