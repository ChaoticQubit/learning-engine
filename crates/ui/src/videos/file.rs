/// The most bytes of a video the program takes.
pub const LARGEST_VIDEO: u64 = 900_000_000;

pub(crate) const TOO_LARGE: &str = "This video is too large. It may have up to 900 MB.";
pub(crate) const NO_VIDEO: &str = "This is not an MP4 or MOV video.";

const MP4: &str = "video/mp4";
const QUICKTIME: &str = "video/quicktime";

/// The content type a chosen file is sent as, or why it is not sent at all.
/// `kind` is what the browser says of it, which may be empty.
pub fn video_type(name: &str, kind: &str, size: u64) -> Result<&'static str, &'static str> {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending);
    let ends = |wanted: &str| ending.is_some_and(|it| it.eq_ignore_ascii_case(wanted));
    let sent_as = match kind {
        MP4 => MP4,
        QUICKTIME => QUICKTIME,
        _ if ends("mov") => QUICKTIME,
        _ if ends("mp4") || ends("m4v") => MP4,
        _ => return Err(NO_VIDEO),
    };
    if size > LARGEST_VIDEO {
        return Err(TOO_LARGE);
    }
    Ok(sent_as)
}
