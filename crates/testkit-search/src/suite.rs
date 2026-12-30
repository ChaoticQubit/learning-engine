/// Makes one test of each check, on a fresh engine from `$fresh`. The caller
/// needs `testkit` to run them.
#[macro_export]
macro_rules! engine_tests {
    ($fresh:expr) => {
        $crate::engine_tests!(@each $fresh;
            learners_and_tenants_never_mix
            the_same_id_is_there_once
            what_is_removed_by_id_is_gone
            what_is_removed_by_topic_is_gone
            a_forgotten_learner_is_gone
            building_again_gives_the_same
            a_hit_holds_a_searched_word
            a_hit_names_its_kind_and_topics
            hits_are_ranked_from_one
            more_words_rank_higher
            topics_and_kinds_narrow
            capitals_and_accents_do_not_matter
            other_writing_systems_are_found
            text_like_a_command_is_plain
            empty_and_long_searches_are_answered
            a_note_of_a_filled_source_is_listed
            notes_of_learners_never_mix
            a_removed_source_takes_its_pieces_and_note
            a_removed_topic_or_learner_takes_the_notes
        );
    };
    (@each $fresh:expr; $($check:ident)+) => {
        $(
            #[test]
            fn $check() {
                testkit::run($crate::$check(&$fresh));
            }
        )+
    };
}
