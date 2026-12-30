use gateway_model::ModelError;

use crate::sift::Dropped;

/// Why nothing was handed over for a proposed question, or for a whole reply.
/// A later one in this list got further through the checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Thrown {
    NoneProposed,
    Declined,
    CutOff,
    BadReply,
    NotAsked,
    ProofTooShort,
    ProofMissing,
    NotOneLine,
    PointsAtText,
    Unnamed,
    YesOrNo,
    AnswerInQuestion,
    Abbreviation,
    SameStatements,
    NoGap,
    LongGap,
    Options,
    RightIsLongest,
    Refused,
    Repeated,
    Known,
    NotCheckable,
    SecondLook,
    KeyDisagrees,
    ProofUnplaced,
    NotQuotable,
}

impl Thrown {
    /// Fixed words that hold no text of the book or of the model.
    pub fn words(self) -> &'static str {
        match self {
            Self::NoneProposed => "the model proposed no question",
            Self::Declined => "the model declined to answer",
            Self::CutOff => "the reply was cut off",
            Self::BadReply => "the reply was not of the asked shape",
            Self::NotAsked => "the question was of a kind not asked for",
            Self::ProofTooShort => "the proof was too short",
            Self::ProofMissing => "the proof is not in the passage",
            Self::NotOneLine => "the question or an answer had a line break",
            Self::PointsAtText => "the question points at the text",
            Self::Unnamed => "the question leaves open what is meant",
            Self::YesOrNo => "the question asks for yes or no",
            Self::AnswerInQuestion => "the answer stands in the question",
            Self::Abbreviation => "the answer is an abbreviation not spelled out",
            Self::SameStatements => "the false statement says what the true one says",
            Self::NoGap => "the sentence had not one gap",
            Self::LongGap => "the answer was too long for a gap",
            Self::Options => "the options blur the right one",
            Self::RightIsLongest => "the right option stands out by its length",
            Self::Refused => "the quiz rules refused it",
            Self::Repeated => "it was proposed twice",
            Self::Known => "it repeats a question the book holds",
            Self::NotCheckable => "it could not be put to a check",
            Self::SecondLook => "the second look did not pass it",
            Self::KeyDisagrees => "the key check did not agree with the answer",
            Self::ProofUnplaced => "the proof stands in no sentence",
            Self::NotQuotable => "the proof could not be saved as a quote",
        }
    }
}

/// Matches each check of a single question to the one of the same name.
macro_rules! named_alike {
    ($why:expr, $($name:ident),+) => {
        match $why {
            $(Dropped::$name => Thrown::$name,)+
            Dropped::Refused(_) => Thrown::Refused,
        }
    };
}

impl From<&Dropped> for Thrown {
    fn from(why: &Dropped) -> Self {
        named_alike!(
            why,
            NotAsked,
            ProofTooShort,
            ProofMissing,
            NotOneLine,
            PointsAtText,
            Unnamed,
            YesOrNo,
            AnswerInQuestion,
            Abbreviation,
            SameStatements,
            NoGap,
            LongGap,
            Options,
            RightIsLongest,
            Repeated
        )
    }
}

impl From<ModelError> for Thrown {
    /// Only an unusable reply is read and thrown out, so the other ways a
    /// model fails never come here.
    fn from(why: ModelError) -> Self {
        match why {
            ModelError::Refused => Self::Declined,
            ModelError::CutOff => Self::CutOff,
            _ => Self::BadReply,
        }
    }
}
