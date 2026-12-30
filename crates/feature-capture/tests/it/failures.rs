use std::fs;

use feature_capture::Ran;
use gateway_store::JobState;

use crate::world::World;

#[tokio::test]
async fn a_broken_video_fails_the_job_after_three_tries() {
    let world = World::with_file(b"not a video".to_vec()).await;
    for _ in 0..3 {
        let Ran::Failed(why) = world.run().await else {
            panic!("a failed run");
        };
        assert_eq!(
            why,
            "the video file is damaged or of a kind that is not read"
        );
        world.wait();
    }
    assert_eq!(world.job().await.state, JobState::Failed);
    assert_eq!(world.run().await, Ran::Nothing);
}

#[tokio::test]
async fn a_folder_that_takes_no_file_fails_the_job_with_no_word_of_the_video() {
    let world = World::new().await;
    fs::write(&world.folder, b"in the way").expect("a file");
    let Ran::Failed(why) = world.run().await else {
        panic!("a failed run");
    };
    assert!(why.starts_with("the video cannot be copied"), "{why}");
    assert_eq!(world.job().await.state, JobState::Queued);
}

#[tokio::test]
async fn a_run_saves_the_moments_and_leaves_no_copy_of_the_video() {
    let world = World::new().await;
    assert_eq!(world.run().await, Ran::Done);
    let progress = world.job().await.progress.expect("progress");
    let moments = progress.matches("\"stretch\"").count();
    assert!(moments >= 3, "{progress}");
    let found = |page| {
        progress
            .matches(&format!("\"page\":{page},\"matched\":63"))
            .count()
    };
    assert_eq!(found(0) + found(2) + found(4), moments, "{progress}");
    let left = fs::read_dir(&world.folder).map(Iterator::count);
    assert_eq!(left.expect("the folder"), 0);
}
