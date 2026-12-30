use std::collections::HashMap;
use std::rc::Rc;

use contract::{BookId, CharRange, Rect};
use dioxus::prelude::*;

use crate::error::BackendError;
use crate::picking::Picking;
use crate::reading::column::Column;
use crate::screens::page::leaf::Loaded;
use crate::screens::page::press::press_when_there;
use crate::screens::page::timer::after;
use crate::screens::questions::drafts::asking::ASK;

/// Long enough for the panel to show a new request.
const SETTLE: i32 = 50;
const TRIES: u32 = 20;

pub(crate) type Held = HashMap<u32, Result<Rc<Loaded>, BackendError>>;

/// What the panel beside the pages was asked for.
#[derive(Clone, PartialEq)]
pub(crate) struct Asked {
    pub(crate) page: u32,
    pub(crate) range: Option<CharRange>,
    /// A question written by hand, not proposed by the AI.
    pub(crate) write: bool,
    /// Which request this is, so that each form starts empty.
    pub(crate) turn: u32,
    pub(crate) loaded: Rc<Loaded>,
}

/// What the parts of the open book share.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Reader {
    pub(crate) book: BookId,
    pub(crate) column: Signal<Rc<Column>>,
    /// The page that is read.
    pub(crate) at: Signal<u32>,
    /// The first and the last page in the window.
    pub(crate) seen: Signal<(u32, u32)>,
    /// The pages to hold, in the order to load them in.
    pub(crate) wanted: Signal<Vec<u32>>,
    pub(crate) held: Signal<Held>,
    /// The words chosen, and the page they stand on.
    pub(crate) picked: Signal<Option<(u32, Picking)>>,
    pub(crate) asked: Signal<Option<Asked>>,
    /// Where the passage of a question stands, by page.
    pub(crate) sought: Signal<Vec<(u32, Rect)>>,
}

pub(crate) fn use_reader(book: BookId, column: Column) -> Reader {
    let reader = Reader {
        book,
        column: use_signal(|| Rc::new(column)),
        at: use_signal(|| 0),
        seen: use_signal(|| (0, 0)),
        wanted: use_signal(Vec::new),
        held: use_signal(Held::new),
        picked: use_signal(|| None),
        asked: use_signal(|| None),
        sought: use_signal(Vec::new),
    };
    use_context_provider(|| reader)
}

impl Reader {
    /// Opens the panel for `asked`. A request for proposals is sent at once, by
    /// the panel's own button once that shows what is asked for now.
    pub(crate) fn ask(mut self, mut asked: Asked) {
        let before = self.asked.peek().as_ref().map_or(0, |asked| asked.turn);
        asked.turn = before.wrapping_add(1);
        let write = asked.write;
        self.asked.set(Some(asked));
        if !write {
            after(SETTLE, || press_when_there(ASK, TRIES));
        }
    }

    /// The page as loaded, if it is held.
    pub(crate) fn loaded(&self, page: u32) -> Option<Rc<Loaded>> {
        let held = self.held.peek();
        held.get(&page)?.as_ref().ok().cloned()
    }
}
