use ui::{LARGEST_VIDEO, video_type};

#[test]
fn a_video_is_sent_as_what_the_browser_or_its_name_says() {
    assert_eq!(video_type("a.bin", "video/mp4", 5), Ok("video/mp4"));
    assert_eq!(video_type("a", "video/quicktime", 5), Ok("video/quicktime"));
    assert_eq!(video_type("IMG_1.MOV", "", 5), Ok("video/quicktime"));
    assert_eq!(video_type("film.Mp4", "", 5), Ok("video/mp4"));
    assert_eq!(video_type("film.m4v", "video/x-m4v", 5), Ok("video/mp4"));
}

#[test]
fn what_is_no_video_is_refused_before_a_byte_is_sent() {
    let why = Err("This is not an MP4 or MOV video.");
    assert_eq!(video_type("book.pdf", "application/pdf", 5), why);
    assert_eq!(video_type("film.webm", "video/webm", 5), why);
    assert_eq!(video_type("noending", "", 5), why);
}

#[test]
fn a_video_that_is_too_large_is_refused_before_a_byte_is_sent() {
    assert!(video_type("a.mp4", "video/mp4", LARGEST_VIDEO).is_ok());
    let why = video_type("a.mp4", "video/mp4", LARGEST_VIDEO + 1);
    assert_eq!(
        why,
        Err("This video is too large. It may have up to 900 MB.")
    );
}
