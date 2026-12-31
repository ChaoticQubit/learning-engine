#[cfg(target_arch = "wasm32")]
mod abort;
mod adding;
mod backend;
mod book;
#[cfg(target_arch = "wasm32")]
mod drafts_stream;
mod error;
mod event;
#[cfg(target_arch = "wasm32")]
mod http;
#[cfg(target_arch = "wasm32")]
mod kept_key;
mod key;
mod keys;
mod nearest;
mod new_id;
mod outgoing;
mod page_key;
mod page_name;
mod page_size;
mod pending;
mod phase;
mod picking;
mod place;
mod questions;
mod reading;
mod refusal;
mod response;
mod routes;
mod scenery;
mod score_shown;
#[cfg(target_arch = "wasm32")]
mod screens;
mod selection;
mod session;
mod study;
mod videos;

pub use adding::{added_note, title_from_file, too_large};
pub use backend::Backend;
pub use book::choice::{Choice, Tick};
pub use book::counted::counted;
pub use book::outline::{Line, Outline};
pub use book::placed::{Placed, placed};
pub use book::promised::{MOST_IN_A_ROUND, promised};
pub use book::tree_move::{TreeMove, row_above, tree_move};
pub use error::BackendError;
pub use event::{Event, Given};
#[cfg(target_arch = "wasm32")]
pub use http::HttpBackend;
pub use key::key_in;
pub use keys::{Action, Focus, Press, action, focus_of};
pub use new_id::new_id;
pub use outgoing::{Outgoing, send};
pub use page_key::{PageKey, page_key};
pub use page_name::{Found, find_page, page_name, place_name};
pub use page_size::{page_number, picture_side, text_scroll};
pub use pending::{Back, Pending};
pub use phase::{Outcome, Phase};
pub use picking::Picking;
pub use place::Place;
pub use questions::draft::{Draft, Kind};
pub use questions::draft_lines::{DraftLines, MOST_LINE};
pub use questions::gap::words_of;
pub use questions::intent::Intent;
pub use questions::listing::{Row, rows};
pub use questions::offer::{About, Offer, Target, offer};
pub use questions::proposal::{Answer, Proposal, Shown, shown};
pub use questions::proposing::{Proposing, Round};
pub use questions::wish::Wish;
pub use reading::column::{Column, Position};
pub use reading::kept::{Kept, opening};
pub use reading::needed::{flung, needed, next_to_load};
pub use reading::renamed::renamed;
pub use refusal::refusal;
pub use response::{check, parse};
pub use routes::{
    accept, answer_ruling, answers, book, books, drafts, judgements, labels, model, new_question,
    page, picture, questions, quote, reject, replace, restore, rounds, score, sections, sizes,
    study_cards,
};
pub use scenery::cover::Cover;
pub use scenery::curve::{hill, smooth};
pub use scenery::light::Light;
pub use scenery::mood::Mood;
pub use scenery::trail::{Spot, round_spot, round_trail, today_spot, today_trail};
pub use score_shown::{ScoreShown, ScoreWords, score_shown};
#[cfg(target_arch = "wasm32")]
pub use screens::app::start;
pub use selection::{Point, Selection, Step};
pub use session::Session;
pub use study::ask_text::ask_text;
pub use study::result::{Mark, Tone, back, ended_line, marks, next_question};
pub use study::strip::{Stop, Strip, light_of, strip};
pub use study::walk::{Walk, walk};
pub use study::when::when;
pub use study::wick_line::{asking_line, done_line, marked_line};
pub use videos::backend::VideoBackend;
pub use videos::file::{LARGEST_VIDEO, video_type};
pub use videos::gave_nothing::gave_nothing;
pub use videos::look::{Looked, Said, going, make_questions, not_sure_left, of_pages, state_of};
pub use videos::routes::{
    keep_mark, mark_questions, marks as book_marks, remove_mark, resume_video, stop_mark_questions,
    stop_video, video, video_pages, videos, videos_state,
};
pub use videos::sending::{Sending, after_sending, sent_words};
pub use videos::sentence::{Piece, in_its_sentence};
pub use videos::sureness::{SURE_FROM, is_sure};
pub use videos::told::{found_words, share, step_words};
pub use videos::way::{Way, fresh, way, way_of};
pub use videos::written::{from_marks, writing_title, written_so_far};
