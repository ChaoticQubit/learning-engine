mod analytics;
mod error;
mod fact;
mod fitting;

pub use analytics::{Analytics, MOST_CARDS};
pub use error::{AnalyticsError, CardRefused, FactError};
pub use fact::{Fact, MOST_LABELS, MOST_NUMBER, MOST_NUMBERS, MOST_TOPICS, NewFact};
pub use fitting::measure_for;
