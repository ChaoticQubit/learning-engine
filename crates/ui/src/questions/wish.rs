use contract::{QuestionKind, Wanted};

/// What the learner asks a model for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wish {
    pub typed: bool,
    pub blank: bool,
    pub choice: bool,
    /// How many questions in all.
    pub count: u8,
}

impl Default for Wish {
    fn default() -> Self {
        Self {
            typed: true,
            blank: true,
            choice: true,
            count: 3,
        }
    }
}

impl Wish {
    /// The wish as the program takes it, or what to tell the learner.
    pub fn wanted(&self) -> Result<Wanted, &'static str> {
        let ticked = [
            (self.typed, QuestionKind::Typed),
            (self.blank, QuestionKind::Blank),
            (self.choice, QuestionKind::Choice),
        ];
        let ticked = ticked.into_iter().filter(|(ticked, _)| *ticked);
        let kinds: Vec<QuestionKind> = ticked.map(|(_, kind)| kind).collect();
        if kinds.is_empty() {
            return Err("Choose at least one kind.");
        }
        Wanted::new(kinds, self.count).map_err(|_| "Choose 1 to 5 questions.")
    }
}
