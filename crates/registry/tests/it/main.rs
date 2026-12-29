use std::sync::Arc;

use registry::{InvalidOptionId, OptionId, Registry, RegistryError};

trait Speaker {
    fn speak(&self) -> &'static str;
}

trait Counter {
    fn count(&self) -> u32;
}

struct Says(&'static str);

impl Speaker for Says {
    fn speak(&self) -> &'static str {
        self.0
    }
}

struct Counts(u32);

impl Counter for Counts {
    fn count(&self) -> u32 {
        self.0
    }
}

fn id(text: &str) -> OptionId {
    text.parse().expect("a valid option id")
}

fn ids(texts: &[&str]) -> Vec<OptionId> {
    texts.iter().map(|text| id(text)).collect()
}

fn speakers(names: &[&'static str]) -> Registry<dyn Speaker> {
    let mut registry: Registry<dyn Speaker> = Registry::new();
    for name in names {
        registry
            .plug(id(name), Arc::new(Says(name)))
            .expect("a new id");
    }
    registry
}

/// Speakers `a`, `b` and `c`, with `a` chosen.
fn a_with_backups(backups: &[&str]) -> Registry<dyn Speaker> {
    let mut registry = speakers(&["a", "b", "c"]);
    registry.choose(&id("a")).expect("a known id");
    registry.set_backups(ids(backups)).expect("valid backups");
    registry
}

fn current(registry: &Registry<dyn Speaker>) -> Option<&'static str> {
    registry.current().ok().map(|(_, option)| option.speak())
}

fn order(registry: &Registry<dyn Speaker>) -> Vec<&'static str> {
    let ordered = registry.in_order().expect("a choice");
    for (id, option) in &ordered {
        assert_eq!(id.as_str(), option.speak());
    }
    ordered.iter().map(|(_, option)| option.speak()).collect()
}

#[test]
fn accepts_small_letters_digits_and_single_hyphens() {
    let longest = "a".repeat(64);
    for text in ["a", "7", "hugging-face", "gpt-4-1", longest.as_str()] {
        let parsed: OptionId = text.parse().expect("a valid option id");
        assert_eq!(parsed.as_str(), text);
        assert_eq!(parsed.to_string(), text);
    }
}

#[test]
fn rejects_any_other_text_and_shows_it() {
    let too_long = "a".repeat(65);
    let bad = [
        "",
        "-",
        "-a",
        "a-",
        "a--b",
        "Ollama",
        "a_b",
        "a b",
        " a",
        "a\n",
        "a.b",
        "caf\u{e9}",
        "\u{663}",
        &too_long,
    ];
    for text in bad {
        let error = text.parse::<OptionId>().expect_err(text);
        assert_eq!(
            error,
            InvalidOptionId {
                text: text.to_owned()
            }
        );
        let shown = error.to_string();
        assert!(shown.contains(&format!("{text:?}")), "{shown}");
    }
}

#[test]
fn a_second_plug_of_one_id_is_refused_and_replaces_nothing() {
    let mut registry = speakers(&["local"]);
    let error = registry.plug(id("local"), Arc::new(Says("intruder"))).err();
    assert_eq!(error, Some(RegistryError::Duplicate(id("local"))));
    assert_eq!(registry.choose(&id("local")), Ok(()));
    assert_eq!(current(&registry), Some("local"));
    assert_eq!(registry.ids().count(), 1);
}

#[test]
fn an_unknown_choice_lists_the_known_ids_and_keeps_the_old_one() {
    let mut registry = speakers(&["ollama", "claude"]);
    registry.choose(&id("ollama")).expect("a known id");
    let error = registry.choose(&id("kimi")).expect_err("an unknown id");
    let unknown = RegistryError::Unknown {
        id: id("kimi"),
        known: ids(&["claude", "ollama"]),
    };
    assert_eq!(error, unknown);
    assert_eq!(
        error.to_string(),
        "unknown option `kimi`; known options: claude, ollama"
    );
    assert_eq!(current(&registry), Some("ollama"));
}

#[test]
fn an_empty_registry_says_it_knows_no_options() {
    let mut registry = speakers(&[]);
    let error = registry.choose(&id("kimi")).expect_err("an unknown id");
    assert_eq!(
        error.to_string(),
        "unknown option `kimi`; known options: none"
    );
}

#[test]
fn nothing_is_chosen_until_asked() {
    let registry = speakers(&["local", "cloud"]);
    assert_eq!(registry.current().err(), Some(RegistryError::NothingChosen));
    assert_eq!(
        registry.in_order().err(),
        Some(RegistryError::NothingChosen)
    );
}

#[test]
fn current_gives_the_id_with_the_option() {
    let mut registry = speakers(&["local", "cloud"]);
    registry.choose(&id("cloud")).expect("a known id");
    let (chosen, option) = registry.current().expect("a choice");
    assert_eq!((chosen, option.speak()), (id("cloud"), "cloud"));
}

#[test]
fn backups_follow_the_choice_in_the_given_order_and_unlisted_stay_out() {
    let mut registry = speakers(&["a", "b", "c", "cloud"]);
    registry.choose(&id("b")).expect("a known id");
    assert_eq!(order(&registry), ["b"]);
    registry
        .set_backups(ids(&["c", "a"]))
        .expect("valid backups");
    assert_eq!(order(&registry), ["b", "c", "a"]);
    registry.set_backups(Vec::new()).expect("no backups");
    assert_eq!(order(&registry), ["b"]);
}

#[test]
fn backups_are_never_offered_while_nothing_is_chosen() {
    let mut registry = speakers(&["a", "b"]);
    registry.set_backups(ids(&["b"])).expect("valid backups");
    assert_eq!(
        registry.in_order().err(),
        Some(RegistryError::NothingChosen)
    );
    registry.choose(&id("a")).expect("a known id");
    assert_eq!(order(&registry), ["a", "b"]);
}

#[test]
fn a_refused_backup_list_changes_nothing() {
    let mut registry = a_with_backups(&["b"]);
    let unknown = RegistryError::Unknown {
        id: id("kimi"),
        known: ids(&["a", "b", "c"]),
    };
    let refused = [
        (["c", "kimi"], unknown),
        (["c", "c"], RegistryError::RepeatedBackup(id("c"))),
        (["c", "a"], RegistryError::ChosenAsBackup(id("a"))),
    ];
    for (list, error) in refused {
        assert_eq!(registry.set_backups(ids(&list)), Err(error));
        assert_eq!(order(&registry), ["a", "b"]);
    }
}

#[test]
fn choosing_a_backup_takes_it_off_the_list_and_demotes_nothing() {
    let mut registry = a_with_backups(&["b", "c"]);
    registry.choose(&id("b")).expect("a known id");
    assert_eq!(order(&registry), ["b", "c"]);
    registry.choose(&id("a")).expect("a known id");
    assert_eq!(order(&registry), ["a", "c"]);
}

#[test]
fn ids_are_sorted_whatever_the_plug_order() {
    let registry = speakers(&["c", "a", "b"]);
    let listed: Vec<&str> = registry.ids().map(OptionId::as_str).collect();
    assert_eq!(listed, ["a", "b", "c"]);
}

#[test]
fn each_error_names_its_option() {
    let cases = [
        (
            RegistryError::Duplicate(id("x1")),
            "`x1` is already plugged in",
        ),
        (
            RegistryError::RepeatedBackup(id("x1")),
            "`x1` is listed twice",
        ),
        (
            RegistryError::ChosenAsBackup(id("x1")),
            "`x1` is the chosen one",
        ),
        (RegistryError::NothingChosen, "no option is chosen"),
    ];
    for (error, part) in cases {
        assert!(error.to_string().contains(part), "{error}");
    }
}

#[test]
fn a_change_in_one_registry_leaves_the_other_alone() {
    let mut voices = speakers(&["local", "cloud"]);
    let mut counters: Registry<dyn Counter> = Registry::default();
    counters
        .plug(id("local"), Arc::new(Counts(1)))
        .expect("the same id in another registry");
    counters.choose(&id("local")).expect("a known id");

    voices.choose(&id("cloud")).expect("a known id");
    voices.set_backups(ids(&["local"])).expect("valid backups");

    let (chosen, counter) = counters.current().expect("a choice");
    assert_eq!((chosen, counter.count()), (id("local"), 1));
    assert_eq!(counters.in_order().expect("a choice").len(), 1);
    assert_eq!(counters.ids().count(), 1);
}

#[test]
fn a_value_already_taken_keeps_working_after_another_choice() {
    let mut registry = speakers(&["old", "new"]);
    registry.choose(&id("old")).expect("a known id");
    let (_, held) = registry.current().expect("a choice");
    registry.choose(&id("new")).expect("a known id");
    assert_eq!(held.speak(), "old");
    assert_eq!(current(&registry), Some("new"));
}
