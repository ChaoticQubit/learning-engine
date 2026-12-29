use contract::{Content, QuestionCard, QuestionId, QuestionState};

/// One question as the list of a book shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub card: QuestionCard,
    pub text: String,
    /// Its page, its kind and whether it is asked.
    pub details: String,
    /// Taken out on this screen, so that it can still be taken back.
    pub removed: bool,
}

/// The questions to list, in the order of the book. A rejected one is gone, unless the learner removed
/// it here: the old version of a changed question is rejected too.
pub fn rows(cards: &[QuestionCard], removed: &[QuestionId]) -> Vec<Row> {
    let row = |card: &QuestionCard| {
        let removed = removed.contains(&card.id);
        (removed || card.state != QuestionState::Rejected).then(|| row(card, removed))
    };
    let mut shown: Vec<Row> = cards.iter().filter_map(row).collect();
    shown.sort_by_key(|row| place(&row.card));
    shown
}

/// Where the passage of a question is. One without a passage comes last.
fn place(card: &QuestionCard) -> (u32, u32) {
    let quote = card.quotes.first();
    quote.map_or((u32::MAX, 0), |quote| {
        (quote.page.get(), quote.range.start())
    })
}

fn row(card: &QuestionCard, removed: bool) -> Row {
    let page = card.quotes.first().map(|quote| quote.page.get() + 1);
    let page = page.map(|page| format!("Page {page} · "));
    let (kind, text) = asked(&card.content);
    let state = state(card.state);
    Row {
        card: card.clone(),
        text,
        details: format!("{}{kind} · {state}", page.unwrap_or_default()),
        removed,
    }
}

fn asked(content: &Content) -> (&'static str, String) {
    match content {
        Content::Typed(typed) => ("Written answer", typed.prompt.clone()),
        Content::Choice(choice) => ("Choice", choice.prompt.clone()),
        Content::Cloze(cloze) => (
            "Blanked word",
            format!("{}____{}", cloze.before, cloze.after),
        ),
    }
}

fn state(state: QuestionState) -> &'static str {
    match state {
        QuestionState::Draft => "Draft",
        QuestionState::Active => "Asked",
        QuestionState::Suspended => "Paused",
        QuestionState::Rejected => "Rejected",
    }
}
