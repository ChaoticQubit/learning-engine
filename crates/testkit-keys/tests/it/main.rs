use std::panic::{AssertUnwindSafe, catch_unwind};

use gateway_keys::{KeyStore, MOST_KEY, Secret};
use testkit_keys::{Fault, MemoryKeys};

testkit_keys::key_store_tests!(MemoryKeys::new());

fn fails(fault: Fault, case: impl Fn(&dyn KeyStore)) {
    let store = MemoryKeys::broken(fault);
    let outcome = catch_unwind(AssertUnwindSafe(|| case(&store)));
    assert!(outcome.is_err(), "no case notices {fault:?}");
}

#[test]
fn each_case_fails_on_a_store_broken_its_way() {
    use testkit_keys as case;

    fails(
        Fault::HoldsFromTheStart,
        case::nothing_is_read_before_a_key_is_kept,
    );
    fails(Fault::ForgetsAtOnce, case::a_key_that_was_kept_is_read);
    fails(Fault::KeepsTheFirst, case::keeping_again_replaces_the_key);
    fails(Fault::OneForAll, case::providers_do_not_mix);
    fails(Fault::KeepsRemoved, case::a_removed_key_is_gone);
    fails(
        Fault::RefusesToRemoveNothing,
        case::removing_where_no_key_is_kept_is_no_error,
    );
    fails(
        Fault::TakesAnyName,
        case::names_that_are_no_provider_are_refused,
    );
}

#[test]
fn a_key_is_one_line_of_printed_letters() {
    let long = "k".repeat(MOST_KEY + 1);
    for bad in ["", "  ", "two words", "two\nlines", "kéy", &long] {
        assert!(Secret::new(bad).is_err(), "{} bytes", bad.len());
    }
    let pasted = Secret::new("  made-up-key-zebra\n").expect("a good key");
    assert!(pasted.expose() == "made-up-key-zebra");
}

#[test]
fn a_key_never_shows_itself() {
    let key = Secret::new("made-up-key-zebra").expect("a good key");

    assert_eq!(format!("{key:?}"), "Secret(hidden)");
}
