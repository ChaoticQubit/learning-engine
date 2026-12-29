use std::error::Error;

use fastembed::TextEmbedding;

/// Exists only to be linked. With no arguments it runs nothing of the library,
/// so no model is ever fetched.
fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.is_empty() {
        println!("embed");
        return Ok(());
    }
    let mut model = TextEmbedding::try_new(Default::default())?;
    println!("{}", model.embed(words, None)?.len());
    Ok(())
}
