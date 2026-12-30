use std::sync::Arc;

use gateway_analytics::Analytics;
use testkit::run;
use testkit_analytics::{MemoryAnalytics, check_engine};

#[test]
fn the_engine_in_memory_passes_every_case() {
    let open = || Arc::new(MemoryAnalytics::default()) as Arc<dyn Analytics>;

    assert_eq!(run(check_engine(open)), Ok(()));
}
