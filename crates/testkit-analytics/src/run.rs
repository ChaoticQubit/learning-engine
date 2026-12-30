use std::sync::Arc;

use gateway_analytics::Analytics;
use testkit_shared::{FailedCases, check_each};

use crate::{answering, keeping, lookback, narrowing, ranked};

pub(crate) type Engine = Arc<dyn Analytics>;
pub(crate) type Outcome = Result<(), String>;

/// One behaviour every engine must have, named for what must hold.
pub(crate) type Case = testkit_shared::Case<[Engine; 2], String>;

fn all() -> impl Iterator<Item = Case> {
    let lists = [
        keeping::cases,
        narrowing::cases,
        answering::cases,
        ranked::cases,
        lookback::cases,
    ];
    lists.into_iter().flat_map(|cases| cases())
}

/// The name of every case, for what must hold.
pub fn case_names() -> Vec<&'static str> {
    all().map(|(name, _)| name).collect()
}

/// Runs every case, each on two fresh engines from `open`, and says which
/// cases failed and why.
pub async fn check_engine(mut open: impl FnMut() -> Engine) -> Result<(), FailedCases> {
    check_each(
        all(),
        async || [open(), open()],
        |case, engines| case(engines),
    )
    .await
}
