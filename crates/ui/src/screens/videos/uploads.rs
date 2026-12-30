use contract::BookId;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use web_sys::{File, XmlHttpRequest};

use crate::videos::file::video_type;
use crate::videos::routes::videos;
use crate::videos::sending::{Sending, after_sending};
use crate::videos::upload::{request, send};

#[derive(Clone, PartialEq)]
struct Chosen {
    book: BookId,
    file: File,
    request: Option<XmlHttpRequest>,
}

/// The one video that is on its way. It is held above the screens, so that it
/// keeps going while the learner looks at something else.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Uploads {
    state: Signal<Option<Sending>>,
    chosen: Signal<Option<Chosen>>,
    turn: Signal<u32>,
    /// Goes up with every video that arrived, so that screens ask again.
    pub(crate) arrived: Signal<u32>,
}

pub(crate) fn use_uploads_provider() {
    let uploads = Uploads {
        state: use_signal(|| None),
        chosen: use_signal(|| None),
        turn: use_signal(|| 0),
        arrived: use_signal(|| 0),
    };
    use_context_provider(|| uploads);
}

impl Uploads {
    /// What is being said of a video for `book`, if one is on its way or did
    /// not get there.
    pub(crate) fn of(self, book: BookId) -> Option<Sending> {
        let chosen = self.chosen.read();
        let ours = chosen.as_ref().is_some_and(|one| one.book == book);
        self.state.read().clone().filter(|_| ours)
    }

    pub(crate) fn send(mut self, book: BookId, file: File) {
        self.stop();
        self.chosen.set(Some(Chosen {
            book,
            file,
            request: None,
        }));
        self.again();
    }

    /// Sends the chosen file from its start.
    pub(crate) fn again(mut self) {
        let Some(mut chosen) = self.chosen.peek().clone() else {
            return;
        };
        let file = chosen.file.clone();
        let total = file.size() as u64;
        let kind = match video_type(&file.name(), &file.type_(), total) {
            Ok(kind) => kind,
            Err(why) => return self.state.set(Some(Sending::Refused(why.to_owned()))),
        };
        let asked = match request(&videos(chosen.book), kind) {
            Ok(asked) => asked,
            Err(why) => return self.state.set(after_sending(Err(why))),
        };
        chosen.request = Some(asked.clone());
        self.chosen.set(Some(chosen));
        self.state.set(Some(Sending::Going { sent: 0, total }));
        let turn = *self.turn.peek() + 1;
        self.turn.set(turn);
        spawn_forever(async move { self.carry(turn, &asked, &file).await });
    }

    async fn carry(mut self, turn: u32, asked: &XmlHttpRequest, file: &File) {
        let total = file.size() as u64;
        let mut state = self.state;
        let told = move |sent| {
            if *self.turn.peek() == turn {
                state.set(Some(Sending::Going { sent, total }));
            }
        };
        let ended = send(asked, file, told).await;
        if *self.turn.peek() != turn {
            return;
        }
        let left = after_sending(ended);
        if left.is_none() {
            self.arrived += 1;
        }
        self.state.set(left);
    }

    /// Ends the sending. The program keeps nothing of a video that is cut off.
    pub(crate) fn stop(mut self) {
        let turn = *self.turn.peek() + 1;
        self.turn.set(turn);
        let asked = self
            .chosen
            .peek()
            .as_ref()
            .and_then(|one| one.request.clone());
        if let Some(asked) = asked {
            drop(asked.abort());
        }
        self.state.set(None);
    }
}
