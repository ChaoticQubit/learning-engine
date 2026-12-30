/// Applies the end of the time of every running job.
pub const EXPIRE: &str = "UPDATE jobs SET
    ended = 'out-of-time',
    state = CASE WHEN attempts < ?2 THEN 'queued' ELSE 'failed' END,
    error = CASE WHEN attempts < ?2 THEN error ELSE ?3 END
    WHERE state = 'running' AND until <= ?1";

/// The first ready job whose kind is wanted, where an event has no kind.
pub const TAKE_NEXT: &str = "SELECT id FROM jobs
    WHERE state = 'queued' AND ready <= ?1
    AND kind IN (SELECT value FROM json_each(?2))
    ORDER BY ready, id LIMIT 1";

/// Whether a key of a learner is queued or running.
pub const KEY_BUSY: &str = "SELECT 1 FROM jobs
    WHERE tenant = ?1 AND learner = ?2 AND key = ?3
    AND state IN ('queued', 'running')";

/// Saves the progress of a claim. Progress that differs from what is saved
/// starts the count of attempts again.
pub(crate) const SAVE_PROGRESS: &str = "UPDATE jobs SET
    attempts = CASE WHEN progress IS ?3 THEN attempts ELSE 1 END,
    progress = ?3, until = ?4
    WHERE id = ?1 AND turn = ?2 AND ended IS NULL";
