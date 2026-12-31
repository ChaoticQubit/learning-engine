use contract::{BookId, MarkQuestions, MarkQuestionsState};
use dioxus::prelude::*;

use crate::scenery::mood::Mood;
use crate::screens::videos::film_button::FilmButton;
use crate::screens::videos::pressed::{Press, Why, use_pressed};
use crate::screens::videos::proposed::Proposed;
use crate::screens::videos::reading::{Bar, Told};
use crate::screens::videos::watched::Watched;
use crate::videos::written::{writing_title, written_so_far};

/// The questions of the kept marks: being written, halted or done.
#[component]
pub(crate) fn Writing(book: BookId, asked: MarkQuestions, left: u32, watched: Watched) -> Element {
    use MarkQuestionsState::{Done, Failed, Idle, Stopped, Waiting, Writing};
    let going = matches!(asked.state, Waiting | Writing);
    let halted = matches!(asked.state, Stopped | Failed);
    let (mood, line) = match asked.state {
        Waiting | Writing => (Mood::Chewing, "Now the questions. I read around each mark."),
        Stopped | Failed => (Mood::Asleep, "I stopped on the way."),
        Done | Idle => (Mood::Glad, "All on the trail."),
    };
    let share = (asked.marks > 0).then_some((asked.marks_done, asked.marks));
    let without = asked.without;
    let again = asked.state == Done && left > 0;
    rsx! {
        Told { mood, line,
            div { role: "status",
                h1 { tabindex: "-1", {writing_title(&asked)} }
            }
            if going {
                Bar { share }
                if let Some(so_far) = written_so_far(&asked) {
                    p { {so_far} }
                }
            }
            if let Some(why) = asked.failure.clone() {
                p { class: "failed", {why} }
            }
            if without > 0 && !again {
                p { class: "quiet", "Marks that gave no question: {without}." }
            }
            if going || halted {
                Ask { book, stop: going, failed: asked.state == Failed, watched }
            }
            Proposed {
                book,
                count: asked.questions,
                left: if again { left } else { 0 },
                watched,
            }
        }
        if asked.state == Done {
            FilmButton { book, label: "Film more pages", how: false, plain: true }
        }
    }
}

/// Stops the writing, or takes it up again.
#[component]
fn Ask(book: BookId, stop: bool, failed: bool, watched: Watched) -> Element {
    let (press, refused, _) = use_pressed(watched);
    let label = match (stop, failed) {
        (true, _) => "Stop",
        (false, true) => "Try again",
        (false, false) => "Go on",
    };
    rsx! {
        div { class: "actions",
            button {
                r#type: "button",
                onclick: move |_| {
                    press.call(if stop { Press::StopWriting(book) } else { Press::Write(book) });
                },
                {label}
            }
        }
        Why { failed: refused }
    }
}
