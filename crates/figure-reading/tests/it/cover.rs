use figure_reading::labels::{check, must_follow, question};
use figure_reading::{Around, Frame, Label, LabelKind, LabelProof, LabelQuestion, Language};

const PLAIN: Around = Around {
    caption: "Figure 4: who calls whom",
    title: "",
};

/// The parts of a call tree, with one name standing twice.
const TEAM: [&str; 8] = [
    "WAN Engineer",
    "SQL Admin",
    "Help Desk Technician",
    "App Server Administrator",
    "Telecom Technician",
    "Telecom Technician",
    "Database Analyst",
    "2024",
];

fn labels(texts: &[&str]) -> Vec<Label> {
    let framed = texts.iter().zip(0..).map(|(text, row)| {
        let top = 10.0 * f64::from(row);
        Label {
            text: (*text).to_owned(),
            frame: Frame {
                left: 100.0,
                top,
                right: 160.0,
                bottom: top + 8.0,
            },
        }
    });
    framed.collect()
}

fn asked(texts: &[&str], at: usize, around: Around) -> Option<LabelQuestion> {
    question(&labels(texts), at, around, Language::English, 0)
}

fn offered(texts: &[&str], at: usize) -> Vec<String> {
    let Some(one) = asked(texts, at, PLAIN) else {
        panic!("no question for {}", texts[at]);
    };
    let mut options = one.options;
    assert_eq!(options[one.right], texts[at]);
    options.sort();
    options
}

#[test]
fn offers_labels_that_could_stand_there() {
    assert_eq!(
        offered(&TEAM, 0),
        [
            "Database Analyst",
            "Help Desk Technician",
            "SQL Admin",
            "WAN Engineer"
        ]
    );
}

#[test]
fn covers_the_label_with_a_little_room_around_it() {
    let Some(one) = asked(&TEAM, 1, PLAIN) else {
        panic!("no question");
    };
    let frame = Frame {
        left: 98.0,
        top: 8.0,
        right: 162.0,
        bottom: 20.0,
    };
    assert_eq!(one.kind, LabelKind::Covered);
    let proof = LabelProof {
        label: "SQL Admin".to_owned(),
        frame,
    };
    assert_eq!(one.proof, proof);
    assert_eq!(
        one.wording,
        "One label of this figure is covered. What stood there?"
    );
}

#[test]
fn keeps_numbers_and_words_apart() {
    let years = [
        "1950",
        "Groundwater",
        "Population",
        "1970",
        "Surface water",
        "1990",
    ];
    assert_eq!(offered(&years, 0), ["1950", "1970", "1990"]);
    assert_eq!(
        offered(&years, 1),
        ["Groundwater", "Population", "Surface water"]
    );
}

#[test]
fn asks_nothing_that_can_be_answered_without_the_figure() {
    let caption = Around {
        caption: "Figure 1: the duties of an SQL admin",
        title: "",
    };
    let title = Around {
        caption: "",
        title: "WAN engineers",
    };
    assert_eq!(asked(&TEAM, 1, caption), None);
    assert_eq!(asked(&TEAM, 0, title), None);
}

#[test]
fn asks_nothing_of_a_label_that_stands_twice_or_within_another() {
    assert_eq!(asked(&TEAM, 4, PLAIN), None);
    let backup = ["Backup", "Tape Backup", "Disposal", "Testing", "Archive"];
    assert_eq!(asked(&backup, 0, PLAIN), None);
}

#[test]
fn offers_nothing_that_says_the_same() {
    let steps = [
        "Right-to-Left",
        "right to left",
        "Masked words",
        "Left-to-Right",
        "No training",
    ];
    assert_eq!(asked(&steps, 0, PLAIN), None);
    assert_eq!(
        offered(&steps, 3),
        ["Left-to-Right", "Masked words", "No training"]
    );
}

#[test]
fn asks_nothing_with_fewer_than_three_options_or_without_a_label() {
    assert_eq!(asked(&["Disposal", "Testing"], 0, PLAIN), None);
    assert_eq!(asked(&["Disposal", "Testing", "Archive"], 7, PLAIN), None);
    assert_eq!(
        asked(&["->", "Testing", "Archive", "Disposal"], 0, PLAIN),
        None
    );
    let mut broken = labels(&TEAM);
    broken[0].frame.right = f64::NAN;
    assert_eq!(question(&broken, 0, PLAIN, Language::English, 0), None);
}

#[test]
fn finds_that_a_stored_label_question_no_longer_follows() {
    let team = labels(&TEAM);
    let Some(stored) = asked(&TEAM, 1, PLAIN) else {
        panic!("no question");
    };
    assert!(check(&team, PLAIN, &stored));
    let told = Around {
        caption: "",
        title: "The SQL admin",
    };
    assert!(!check(&team, told, &stored));
    let mut moved = team.clone();
    moved[1].frame.left += 1.0;
    assert!(!check(&moved, PLAIN, &stored));
    let mut renamed = team.clone();
    renamed[0].text = "WAN Manager".to_owned();
    assert!(!check(&renamed, PLAIN, &stored));
    let mut wrong = stored.clone();
    wrong.right = (wrong.right + 1) % wrong.options.len();
    assert!(!check(&team, PLAIN, &wrong));
    let mut twice = stored.clone();
    twice.options.push(twice.options[0].clone());
    assert!(!check(&team, PLAIN, &twice));
    let mut reworded = stored;
    reworded.wording.push('?');
    assert!(!check(&team, PLAIN, &reworded));
}

#[test]
#[should_panic(expected = "does not follow from the labels")]
fn stops_at_a_label_question_that_its_labels_do_not_bear_out() {
    let Some(mut stored) = asked(&TEAM, 1, PLAIN) else {
        panic!("no question");
    };
    stored.right = (stored.right + 1) % stored.options.len();
    must_follow(&labels(&TEAM), PLAIN, &stored);
}
