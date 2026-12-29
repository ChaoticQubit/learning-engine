/// What a row says of the questions below it, as the program counted them.
pub fn counted(questions: u32, due: u32) -> String {
    let asked = match questions {
        0 => return "No questions".to_owned(),
        1 => "1 question".to_owned(),
        many => format!("{many} questions"),
    };
    match due {
        0 => asked,
        due => format!("{asked}, {due} due"),
    }
}
