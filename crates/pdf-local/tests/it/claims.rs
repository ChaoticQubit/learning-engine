//! Pictures that say they have more pixels than a page may ask for. Their data
//! is one byte, so none of them is costly to draw.

use contract::{LongestSide, Picture};
use gateway_pdf::PdfError;
use testkit::pdf::file;

use crate::pdf_file::{FIRST, open, stream};

const OVER: (u32, u32) = (12_000, 9_000);
const UNDER: (u32, u32) = (10_000, 9_999);

/// A picture in gray of one bit, with `more` in its dictionary.
fn image((width, height): (u32, u32), more: &str, data: &str) -> String {
    let length = data.len();
    format!(
        "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /BitsPerComponent 1 \
         /ColorSpace /DeviceGray {more} /Length {length} >>\nstream\n{data}\nendstream"
    )
}

/// A stream that draws the picture `I`, the fifth object, with `dictionary`.
fn drawing(dictionary: &str) -> String {
    let content = "q 100 0 0 100 0 0 cm /I Do Q";
    let length = content.len();
    format!(
        "<< {dictionary} /Resources << /XObject << /I 5 0 R >> >> /Length {length} >>\n\
         stream\n{content}\nendstream"
    )
}

/// The first picture of one page with these resources and `more` in its
/// dictionary, with `objects` numbered from 5.
fn shown(
    resources: &str,
    more: &str,
    content: &str,
    objects: &[String],
) -> Result<Picture, PdfError> {
    let mut all = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Contents 4 0 R {more} \
             /Resources << {resources} >> >>"
        ),
        stream(content),
    ];
    all.extend_from_slice(objects);
    let document = open(file(&all, "")).expect("the sample opens");
    let side = LongestSide::new(100).expect("a side in range");
    document.picture(FIRST, side)
}

fn refused(resources: &str, more: &str, content: &str, objects: &[String]) -> Option<PdfError> {
    shown(resources, more, content, objects).err()
}

#[test]
fn a_page_with_a_picture_of_too_many_pixels_is_not_drawn() {
    let objects = [image(OVER, "", "0")];

    let why = refused("/XObject << /I 5 0 R >>", "", "/I Do", &objects);

    assert_eq!(why, Some(PdfError::TooLarge));
}

#[test]
fn a_picture_of_too_many_pixels_is_found_in_a_mask_of_a_small_one() {
    for mask in ["/SMask", "/Mask"] {
        let small = image((1, 1), &format!("{mask} 6 0 R"), "0");
        let objects = [small, image(OVER, "", "0")];

        let why = refused("/XObject << /I 5 0 R >>", "", "/I Do", &objects);

        assert_eq!(why, Some(PdfError::TooLarge), "{mask}");
    }
}

#[test]
fn a_picture_of_too_many_pixels_is_found_behind_what_draws_it() {
    let form = "/Type /XObject /Subtype /Form /BBox [0 0 100 100]";
    let tile =
        "/PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 100 100] /XStep 100 /YStep 100";
    let soft = "/ExtGState << /S << /SMask << /S /Luminosity /G 6 0 R >> >> >>";
    let letter = "/Font << /T << /Type /Font /Subtype /Type3 /FontBBox [0 0 1 1] \
                  /FontMatrix [1 0 0 1 0 0] /CharProcs << >> /Encoding << >> /FirstChar 0 \
                  /LastChar 0 /Widths [1] /Resources << /XObject << /I 5 0 R >> >> >> >>";
    let cases = [
        ("/XObject << /F 6 0 R >>", "/F Do", drawing(form)),
        (
            "/Pattern << /P 6 0 R >>",
            "/Pattern cs /P scn 0 0 100 100 re f",
            drawing(tile),
        ),
        (soft, "/S gs 0 0 100 100 re f", drawing(form)),
        (letter, "", stream("")),
    ];
    for (resources, content, second) in cases {
        let objects = [image(OVER, "", "0"), second];

        let why = refused(resources, "", content, &objects);

        assert_eq!(why, Some(PdfError::TooLarge), "{resources}");
    }
}

#[test]
fn a_picture_of_too_many_pixels_is_found_in_what_is_stuck_on_the_page() {
    let form = "/Type /XObject /Subtype /Form /BBox [0 0 100 100]";
    let note =
        "/Annots [<< /Type /Annot /Subtype /Stamp /Rect [0 0 100 100] /AP << /N 6 0 R >> >>]";
    let objects = [image(OVER, "", "0"), drawing(form)];

    assert_eq!(refused("", note, "", &objects), Some(PdfError::TooLarge));
}

/// The picture is black all over and packed twice in runs of one byte.
#[test]
fn a_page_with_a_picture_just_under_the_most_pixels_is_drawn() {
    let bytes = UNDER.0.div_ceil(8) * UNDER.1;
    let (runs, rest) = (bytes / 128, bytes % 128);
    let mut data = "8100".repeat(runs as usize);
    if rest > 0 {
        data.push_str(&format!("{:02X}00", 257 - rest));
    }
    data.push_str("80>");
    let packed = "/Filter [/ASCIIHexDecode /RunLengthDecode]";
    let objects = [image(UNDER, packed, &data)];

    let drawn = shown(
        "/XObject << /I 5 0 R >>",
        "",
        "q 100 0 0 100 0 0 cm /I Do Q",
        &objects,
    );

    let drawn = drawn.expect("a picture");
    assert_eq!(drawn.pixels()[..4], [0, 0, 0, 255]);
}

/// Pictures of pages that are not drawn are not looked at.
#[test]
fn a_note_that_points_back_to_its_page_is_drawn() {
    let note = "/Annots [<< /Type /Annot /Subtype /Text /Rect [0 0 1 1] /P 3 0 R >>]";

    assert!(shown("", note, "", &[]).is_ok());
}

#[test]
fn a_page_with_more_behind_it_than_is_looked_through_is_not_drawn() {
    let many = "[] ".repeat(1_000_001);
    let resources = format!("/Font << /F << /Many [{many}] >> >>");

    assert_eq!(refused(&resources, "", "", &[]), Some(PdfError::TooLarge));
}
