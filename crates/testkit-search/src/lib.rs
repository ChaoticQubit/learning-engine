mod finding;
mod fold;
mod keeping;
mod memory;
mod notes;
mod samples;
mod suite;

pub use finding::{
    a_hit_holds_a_searched_word, a_hit_names_its_kind_and_topics,
    capitals_and_accents_do_not_matter, empty_and_long_searches_are_answered,
    hits_are_ranked_from_one, more_words_rank_higher, other_writing_systems_are_found,
    text_like_a_command_is_plain, topics_and_kinds_narrow,
};
pub use keeping::{
    a_forgotten_learner_is_gone, building_again_gives_the_same, learners_and_tenants_never_mix,
    the_same_id_is_there_once, what_is_removed_by_id_is_gone, what_is_removed_by_topic_is_gone,
};
pub use memory::{Fault, MemorySearch};
pub use notes::{
    a_note_of_a_filled_source_is_listed, a_removed_source_takes_its_pieces_and_note,
    a_removed_topic_or_learner_takes_the_notes, notes_of_learners_never_mix,
};
pub use samples::{matching, me, piece, put};
