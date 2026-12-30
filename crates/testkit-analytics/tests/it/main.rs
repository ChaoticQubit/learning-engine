use std::collections::BTreeSet;
use std::sync::Arc;

use gateway_analytics::Analytics;
use testkit::run;
use testkit_analytics::{FailedCases, MemoryAnalytics, case_names, check_engine};

use crate::faulty::{Fault, Faulty};

mod faulty;

const ONCE: &str = "the_same_id_twice_counts_once";
const NEWER: &str = "the_newer_fact_of_an_id_counts";
const ORDER: &str = "the_order_of_facts_does_not_matter";
const LEARNERS: &str = "two_learners_never_mix";
const TENANTS: &str = "two_tenants_never_mix";
const FORGET: &str = "forgetting_a_learner_leaves_the_others";
const AGAIN: &str = "forgetting_and_taking_again_gives_the_same_tables";
const DAYS: &str = "the_days_of_a_period_are_the_learners_and_both_ends_count";
const TOPIC: &str = "a_filter_by_topic_keeps_what_is_about_it";
const LABEL: &str = "a_filter_by_label_keeps_what_carries_it";
const FILTERS: &str = "every_filter_of_a_card_narrows";
const PRESSED: &str = "a_filter_by_the_value_of_a_row_gives_that_row";
const UNREAD: &str = "a_filter_the_engine_cannot_read_is_refused";
const KNOWN: &str = "a_question_known_before_the_period_and_forgotten_in_it_counts";
const HIDDEN: &str = "a_filter_never_hides_the_answer_that_makes_a_lapse";
const NO_QUESTION: &str = "answers_about_no_question_make_no_lapse";
const RUN: &str = "a_run_of_days_is_not_cut_at_the_start_of_the_period";
const REFUSED: &str = "a_refused_card_leaves_the_others_answered";
const MANY: &str = "cards_past_the_most_are_refused";
const FITS: &str = "every_measure_fits_each_of_its_splits";
const NOTHING: &str = "no_facts_give_tables_with_no_rows";
const ALONE: &str = "each_card_of_one_call_answers_as_it_does_alone";
const PAIRS: &str = "a_card_of_two_splits_has_a_column_for_each";
const TOP: &str = "the_top_rows_are_the_largest_of_all_ties_as_in_the_whole_table";
const LAST: &str = "the_last_rows_are_those_with_the_newest_fact";
const LONG: &str = "a_table_too_long_whole_still_has_top_rows";

const CAUGHT: [(Fault, &[&str]); 36] = [
    (Fault::CountsTwice, &[ONCE, NEWER]),
    (Fault::KeepsTheOlder, &[NEWER]),
    (Fault::DropsAnEarlierMoment, &[ORDER]),
    (Fault::MixesLearners, &[LEARNERS, FORGET]),
    (Fault::MixesTenants, &[TENANTS]),
    (Fault::ForgetsNothing, &[FORGET, AGAIN]),
    (Fault::ForgetsEveryone, &[FORGET]),
    (Fault::RemembersForgottenIds, &[AGAIN]),
    (Fault::UsesUtcDays, &[DAYS]),
    (Fault::DropsTheFirstDay, &[DAYS]),
    (Fault::DropsTheLastDay, &[DAYS]),
    (Fault::IgnoresTopics, &[TOPIC, FILTERS, PRESSED]),
    (Fault::IgnoresLabels, &[LABEL, FILTERS, PRESSED]),
    (Fault::KeepsOnlyTheFirstFilter, &[FILTERS]),
    (Fault::RefusesAllTogether, &[REFUSED, MANY]),
    (Fault::AnswersAnUnknownMeasure, &[REFUSED]),
    (Fault::AnswersAnUnknownSplit, &[REFUSED]),
    (Fault::AnswersAnyNumberOfCards, &[MANY]),
    (Fault::NamesAWrongUnit, &[FITS]),
    (Fault::AnswersNothing, &[ONCE, ORDER, FITS]),
    (Fault::AddsARowToNothing, &[NOTHING]),
    (Fault::RefusesEverySplit, &[FITS]),
    (Fault::KeepsTheLaterMoment, &[NEWER]),
    (Fault::NamesTheNextDay, &[DAYS]),
    (Fault::SharesThePeriodOfTheFirstCard, &[ALONE]),
    (Fault::DropsTheSecondSplit, &[PAIRS]),
    (Fault::IgnoresTop, &[TOP, LAST, LONG]),
    (Fault::TakesTheLargestForTheLast, &[LAST]),
    (Fault::CountsOnlyTheRowsGiven, &[TOP, LAST, LONG]),
    (Fault::BreaksTiesBackwards, &[TOP]),
    (Fault::CutsAfterTheRowLimit, &[LONG]),
    (Fault::AnswersAnUnfitFilter, &[UNREAD]),
    (Fault::CutsTheHistoryAtThePeriod, &[KNOWN, RUN]),
    (Fault::HidesAnswersByTheFilters, &[HIDDEN]),
    (Fault::LooksBackForEveryMeasure, &[KNOWN, RUN]),
    (Fault::TakesNoQuestionForOne, &[NO_QUESTION]),
];

fn caught(fault: Fault) -> Vec<&'static str> {
    let open = move || Arc::new(Faulty::new(fault)) as Arc<dyn Analytics>;
    let failed = run(check_engine(open)).err().into_iter();
    let cases = failed.flat_map(|FailedCases(cases)| cases);
    cases.map(|case| case.name).collect()
}

#[test]
fn the_engine_in_memory_passes_every_case() {
    let open = || Arc::new(MemoryAnalytics::default()) as Arc<dyn Analytics>;

    assert_eq!(run(check_engine(open)), Ok(()));
}

#[test]
fn every_broken_engine_is_caught() {
    let missed: Vec<_> = CAUGHT
        .iter()
        .filter_map(|&(fault, cases)| {
            let failed = caught(fault);
            let missing = cases.iter().any(|case| !failed.contains(case));
            missing.then_some((fault, failed))
        })
        .collect();

    assert_eq!(missed, []);
}

#[test]
fn every_case_fails_on_some_broken_engine() {
    let listed: BTreeSet<_> = CAUGHT.iter().flat_map(|(_, cases)| cases.iter()).collect();
    let names: Vec<_> = case_names();
    let unproven: Vec<_> = names.iter().filter(|name| !listed.contains(name)).collect();

    assert_eq!((names.len(), unproven), (26, Vec::new()));
}
