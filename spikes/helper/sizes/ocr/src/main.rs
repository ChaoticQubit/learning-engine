use std::error::Error;
use std::path::Path;

use oar_ocr::oarocr::OAROCRBuilder;
use oar_ocr::utils::load_image;

/// Exists only to be linked. With no arguments it runs nothing of the library.
fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [detector, recogniser, letters, image] = words.as_slice() else {
        println!("ocr");
        return Ok(());
    };
    let ocr = OAROCRBuilder::new(detector.as_str(), recogniser.as_str(), letters).build()?;
    let found = ocr.predict(&[load_image(Path::new(image))?])?;
    println!("{}", found.len());
    Ok(())
}
