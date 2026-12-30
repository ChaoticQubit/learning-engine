use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::reading::column::Position;
use crate::reading::kept::Kept;
use crate::reading::needed::{flung, needed};
use crate::screens::page::loader::drop_blurred;
use crate::screens::page::memory::keep;
use crate::screens::page::reader::Reader;
use crate::screens::page::sight::Sight;
use crate::screens::page::timer::{Timer, use_timer};

/// How long a fast scroll must rest before its pages are loaded.
const REST: i32 = 120;

/// The scroll as it was last seen.
#[derive(Clone, Copy, Default)]
struct Seen {
    spot: Position,
    width: f64,
}

/// Follows the window: which pages are seen, which are read and which to load.
/// Gives what looks again, for after the screen has scrolled by itself.
pub(crate) fn use_follow(reader: Reader) -> Callback<()> {
    let seen = use_signal(Seen::default);
    let publish = use_callback(move |()| publish(reader));
    let rest = use_timer();
    let look = use_callback(move |()| look(reader, seen, &rest, publish));
    let resized = use_callback(move |()| resized(reader, seen, look));
    use_hook(move || listen(look, resized));
    use_drop(silence);
    look
}

fn look(reader: Reader, mut seen: Signal<Seen>, rest: &Timer, publish: Callback<()>) {
    let Some(sight) = Sight::now() else {
        return;
    };
    let column = reader.column.peek().clone();
    let top = sight.spot(&column, sight.line());
    let read = sight.spot(&column, sight.height / 3.0).page;
    let bottom = sight.spot(&column, sight.height).page;
    let before = *seen.peek();
    let moved =
        column.height_of(top, sight.width, 0.0) - column.height_of(before.spot, sight.width, 0.0);
    set_if_new(reader.seen, (top.page, bottom.max(top.page)));
    set_if_new(reader.at, read);
    keep(
        reader.book,
        Kept {
            at: read,
            spot: top,
        },
    );
    rest.stop();
    match flung(moved, sight.height) {
        true => rest.set(REST, move || publish.call(())),
        false => publish.call(()),
    }
    seen.set(Seen {
        spot: top,
        width: sight.width,
    });
}

fn publish(reader: Reader) {
    let (first, last) = *reader.seen.peek();
    let count = reader.column.peek().count();
    let wanted = needed(first, last, *reader.at.peek(), count);
    set_if_new(reader.wanted, wanted);
}

/// A new width moves every page, so the reader's place is put back.
fn resized(reader: Reader, seen: Signal<Seen>, look: Callback<()>) {
    let before = *seen.peek();
    let Some(sight) = Sight::now() else {
        return;
    };
    if (sight.width - before.width).abs() >= 1.0 {
        sight.show(&reader.column.peek(), before.spot, sight.line());
        drop_blurred(reader);
    }
    look.call(());
}

fn set_if_new<T: PartialEq + 'static>(mut signal: Signal<T>, value: T) {
    if *signal.peek() != value {
        signal.set(value);
    }
}

fn listen(scrolled: Callback<()>, resized: Callback<()>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let scroll = Closure::<dyn FnMut()>::new(move || scrolled.call(()));
    window.set_onscroll(Some(scroll.into_js_value().unchecked_ref()));
    let resize = Closure::<dyn FnMut()>::new(move || resized.call(()));
    window.set_onresize(Some(resize.into_js_value().unchecked_ref()));
}

fn silence() {
    if let Some(window) = web_sys::window() {
        window.set_onscroll(None);
        window.set_onresize(None);
    }
}
