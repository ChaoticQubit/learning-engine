use async_trait::async_trait;
use contract::{Card, Measure, Scope, Table};

use crate::{AnalyticsError, CardRefused, Fact};

/// The most cards that one call of [`Analytics::ask`] answers.
pub const MOST_CARDS: usize = 32;

/// An engine that works out measures from facts. It holds nothing that cannot
/// be built again with [`Analytics::forget`] and [`Analytics::take`].
#[async_trait]
pub trait Analytics: Send + Sync {
    /// Takes facts in, in any order. A fact with the id of one its scope holds
    /// takes the place of that one, also within one call.
    async fn take(&self, facts: &[Fact]) -> Result<(), AnalyticsError>;

    /// Drops every fact of this learner of this tenant, and no other.
    async fn forget(&self, scope: &Scope) -> Result<(), AnalyticsError>;

    /// Every measure the engine works out, each id once.
    fn catalogue(&self) -> Vec<Measure>;

    /// One answer for each card, in order, from the facts of `scope` that are
    /// [`within`](Fact::within) its period and pass every one of its filters.
    /// [`measure_for`](crate::measure_for) refuses a card for its measure,
    /// splits or place, and an engine refuses too many rows, or a filter whose
    /// split it does not have or whose value no row of it can hold, itself. A
    /// filter keeps the facts that stand in the row of its value when a table
    /// is split by its split. A table has one column for each split, named by
    /// it, then one named by the measure in its unit; further columns may
    /// follow. No two rows agree in every split column, the column of the
    /// split `day` holds days, and equal facts give equal tables. A card that
    /// no fact counts for gives a table with no rows.
    ///
    /// Two measures also look at facts before the period, and at none after it.
    /// For `lapses`, what a question was known by is every earlier answer,
    /// whatever the filters; the filters and the period choose the lapse. For
    /// `days-in-a-row`, a run goes back past the first day among the facts
    /// that pass the filters, and such a run gives a row even if no fact of
    /// the period does.
    ///
    /// A card with a [`Top`](contract::Top) gets the rows of the whole table
    /// sorted by the measure, largest first, or by the newest fact each row
    /// counts, newest first; rows that tie keep the order of the whole table.
    /// Only the rows asked for are given, the table says how many there were,
    /// and a whole table too long to give does not refuse the card.
    async fn ask(
        &self,
        scope: &Scope,
        cards: &[Card],
    ) -> Result<Vec<Result<Table, CardRefused>>, AnalyticsError>;
}
