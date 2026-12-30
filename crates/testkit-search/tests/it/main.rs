use std::panic::{AssertUnwindSafe, catch_unwind};

use gateway_search::SearchIndex;
use testkit_search::{Fault, MemorySearch, matching, me, piece, put};

testkit_search::engine_tests!(MemorySearch::new());

fn fails(fault: Fault, check: impl AsyncFn(&dyn SearchIndex)) {
    let index = MemorySearch::broken(fault);
    let outcome = catch_unwind(AssertUnwindSafe(|| testkit::run(check(&index))));
    assert!(outcome.is_err(), "no check notices {fault:?}");
}

#[test]
fn each_check_fails_on_an_engine_broken_its_way() {
    use testkit_search as check;

    fails(Fault::OneScopeForAll, check::learners_and_tenants_never_mix);
    fails(Fault::KeepsBothOfAnId, check::the_same_id_is_there_once);
    fails(Fault::KeepsRemovedIds, check::what_is_removed_by_id_is_gone);
    fails(
        Fault::KeepsRemovedTopics,
        check::what_is_removed_by_topic_is_gone,
    );
    fails(Fault::KeepsForgotten, check::a_forgotten_learner_is_gone);
    fails(Fault::OrderOfArrival, check::building_again_gives_the_same);
    fails(Fault::FindsEverything, check::a_hit_holds_a_searched_word);
    fails(Fault::RanksFromZero, check::hits_are_ranked_from_one);
    fails(
        Fault::ForgetsTopicsOfHits,
        check::a_hit_names_its_kind_and_topics,
    );
    fails(Fault::FewerWordsFirst, check::more_words_rank_higher);
    fails(Fault::IgnoresFilters, check::topics_and_kinds_narrow);
    fails(
        Fault::ExactLetters,
        check::capitals_and_accents_do_not_matter,
    );
    fails(Fault::AsciiOnly, check::other_writing_systems_are_found);
    fails(Fault::ObeysCommands, check::text_like_a_command_is_plain);
    fails(
        Fault::FailsOnNoWord,
        check::empty_and_long_searches_are_answered,
    );
}

#[test]
fn each_check_of_the_notes_fails_on_an_engine_broken_its_way() {
    use testkit_search as check;

    fails(
        Fault::KeepsTheFirstNote,
        check::a_note_of_a_filled_source_is_listed,
    );
    fails(Fault::OneScopeForNotes, check::notes_of_learners_never_mix);
    fails(
        Fault::KeepsRemovedSources,
        check::a_removed_source_takes_its_pieces_and_note,
    );
    fails(
        Fault::RemovesEveryKindOfASource,
        check::a_removed_source_takes_its_pieces_and_note,
    );
    fails(
        Fault::KeepsNotesOfRemoved,
        check::a_removed_topic_or_learner_takes_the_notes,
    );
}

#[test]
fn a_piece_removed_during_a_search_is_found_or_not() {
    let index = MemorySearch::new();
    std::thread::scope(|threads| {
        threads.spawn(|| {
            for _ in 0..2_000 {
                testkit::run(put(&index, &me(), vec![piece(1, "cell")]));
                testkit::run(index.forget(&me())).expect("forgotten");
            }
        });
        for _ in 0..2_000 {
            let found = testkit::run(matching(&index, &me(), "cell"));
            assert!(found.is_empty() || found == [1], "{found:?}");
        }
    });
}
