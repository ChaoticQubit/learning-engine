use contract::{
    BookId, CaptureId, HighlightId, Mark, MarkKind, MarkState, NewMark, PageIndex, PageState,
    Sureness, Timestamp, VideoCard, VideoPage, VideosState,
};
use pinned::{A, B, C, pinned, uuid};

#[test]
fn a_video_and_its_pages_are_pinned() {
    let video = VideoCard {
        id: CaptureId::from_uuid(uuid(A)),
        book: BookId::from_uuid(uuid(B)),
        added: Timestamp::from_millis(5),
    };
    pinned(video, &format!(r#"{{"id":"{A}","book":"{B}","added":5}}"#));
    let unread = VideoPage {
        number: 2,
        page: None,
        state: PageState::NotReadable,
    };
    pinned(unread, r#"{"number":2,"page":null,"state":"not-readable"}"#);
}

#[test]
fn a_saved_mark_is_pinned_with_what_was_found_beside_it() {
    let mark = Mark {
        video: Some(CaptureId::from_uuid(uuid(A))),
        book: BookId::from_uuid(uuid(B)),
        page: PageIndex::new(3),
        state: MarkState::Kept,
        questions: 2,
        found: NewMark {
            id: HighlightId::from_uuid(uuid(C)),
            kind: MarkKind::Underline,
            ranges: super::mark::ranges(&[(1, 4)]).expect("a range"),
            words: "abc".to_owned().try_into().expect("words"),
            sure: Sureness::try_from(0.21).expect("sure"),
        },
    };
    let json = format!(
        r#"{{"video":"{A}","book":"{B}","page":3,"state":"kept","questions":2,"id":"{C}","kind":"underline","ranges":[{{"start":1,"end":4}}],"words":"abc","sure":0.21}}"#
    );
    pinned(mark, &json);
}

#[test]
fn whether_videos_can_be_read_is_pinned() {
    let off = VideosState {
        ready: false,
        why: Some("no".to_owned()),
    };
    pinned(off, r#"{"ready":false,"why":"no"}"#);
}
