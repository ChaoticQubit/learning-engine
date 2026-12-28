# learning-engine

A free and open source way to remember what you read in physical books. The name is temporary.

**Status: just started. Nothing here is usable yet.**

## What it will do

1. You read a book and mark it with a pencil, a pen or a highlighter.
2. You film the marked pages with your phone and add the PDF of the book.
3. It finds your marks in the PDF and writes questions about them.
4. You answer. What you get wrong comes back sooner.
5. It links ideas across books, even ones you read months apart.

## How it is built

- Rust, split into small crates.
- Use it as an app, as a Rust library, or over HTTP.
- Everything with more than one option, such as the AI model, the OCR engine or the database, sits behind its own gateway and can be swapped.
- Your data stays on your device unless you choose a cloud service.

## Licence

Either the [MIT licence](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your choice.
