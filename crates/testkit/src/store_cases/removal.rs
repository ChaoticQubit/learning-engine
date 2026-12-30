use std::sync::Arc;

use contract::{MarkState, PageIndex, Place, SectionRole};
use gateway_store::{Book, Question, Store, StoreError, StoredSection, Video};

use super::case::{Case, Outcome, Why, at, cases, equal, mine, other, refused};
use super::marks::{decide, filmed, keep, three_marks};
use super::places::save_answered;
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_removed_video_leaves_decided_marks,
        a_removed_mark_stays_out,
        a_file_in_use_stays_when_a_video_is_removed,
        only_the_owner_removes_a_video,
        a_removed_book_takes_all_of_it_along,
        a_removed_book_can_be_added_as_new,
        only_the_owner_removes_a_book,
        a_removed_book_leaves_the_questions_of_others,
    ]
}

/// Gives my learner the book of 1, a video of `number` with its file, and on
/// page 2 of the book three marks: 1 is kept, 2 removed and 3 waiting.
async fn decided(store: &dyn Store, number: u64) -> Result<Video, Why> {
    let video = filmed(store, number).await?;
    let file = Arc::from(*b"video");
    store.put_file(&mine(), &video.hash, file).await?;
    found_again(store, &video).await?;
    decide(store, samples::id(1), samples::id(2)).await?;
    Ok(video)
}

async fn found_again(store: &dyn Store, video: &Video) -> Outcome {
    keep(store, video.id, 0, 2, &three_marks()?).await
}

/// Number, state and whether it still names a video, of each mark.
async fn standing(store: &dyn Store) -> Result<Vec<(u128, MarkState, bool)>, StoreError> {
    let marks = store.marks(&mine(), samples::book(1).id).await?;
    Ok(marks
        .iter()
        .map(|mark| {
            let number = mark.found.id.uuid().as_u128();
            (number, mark.state, mark.video.is_some())
        })
        .collect())
}

const DECIDED: [(u128, MarkState, bool); 2] =
    [(1, MarkState::Kept, false), (2, MarkState::Removed, false)];

async fn added_and_removed(store: &dyn Store) -> Result<Video, Why> {
    let video = decided(store, 1).await?;
    store.remove_video(&mine(), video.id).await?;
    Ok(video)
}

async fn a_removed_video_leaves_decided_marks(store: Arc<dyn Store>) -> Outcome {
    let video = added_and_removed(&*store).await?;
    equal(standing(&*store).await?, DECIDED.to_vec(), "the marks")?;
    equal(store.video(&mine(), video.id).await?, None, "the video")?;
    let listed = store.videos(&mine(), video.book).await?;
    equal(listed, Vec::new(), "the videos")?;
    let pages = store.video_pages(&mine(), video.id).await;
    refused(pages, &StoreError::NotFound, "its pages")?;
    let file = store.file(&mine(), &video.hash).await;
    refused(file, &StoreError::NotFound, "its file")?;
    let again = store.remove_video(&mine(), video.id).await;
    refused(again, &StoreError::NotFound, "removing it again")
}

async fn no_pages(store: &dyn Store, video: &Video) -> Outcome {
    let pages = store.video_pages(&mine(), video.id).await?;
    equal(pages, Vec::new(), "no page of the video")
}

async fn second_book(store: &dyn Store) -> Result<Book, StoreError> {
    let second = samples::book(2);
    store.add_book(&mine(), &second, &[], &[]).await?;
    Ok(second)
}

async fn a_removed_mark_stays_out(store: Arc<dyn Store>) -> Outcome {
    let video = added_and_removed(&*store).await?;
    store.add_video(&mine(), &video, &[]).await?;
    no_pages(&*store, &video).await?;
    found_again(&*store, &video).await?;
    let mut want = DECIDED.to_vec();
    want.push((3, MarkState::Waiting, true));
    equal(
        standing(&*store).await?,
        want,
        "only the waiting one is new",
    )
}

async fn a_file_in_use_stays_when_a_video_is_removed(store: Arc<dyn Store>) -> Outcome {
    let video = decided(&*store, 1).await?;
    let second = second_book(&*store).await?;
    let same_file = Video {
        hash: video.hash,
        ..samples::video(2, second.id)
    };
    let of_a_book = Video {
        hash: second.hash,
        ..samples::video(3, video.book)
    };
    let file = Arc::from(*b"%PDF");
    store.put_file(&mine(), &second.hash, file).await?;
    store.add_video(&mine(), &same_file, &[]).await?;
    store.add_video(&mine(), &of_a_book, &[]).await?;
    store.remove_video(&mine(), video.id).await?;
    store.file(&mine(), &video.hash).await?;
    store.remove_video(&mine(), of_a_book.id).await?;
    store.file(&mine(), &second.hash).await?;
    Ok(())
}

async fn only_the_owner_removes_a_video(store: Arc<dyn Store>) -> Outcome {
    let video = decided(&*store, 1).await?;
    let before = standing(&*store).await?;
    let removed = store.remove_video(&other(), video.id).await;
    refused(removed, &StoreError::NotFound, "my video")?;
    equal(store.video(&mine(), video.id).await?, Some(video), "mine")?;
    equal(standing(&*store).await?, before, "my marks")?;
    store.file(&mine(), &video.hash).await?;
    Ok(())
}

/// Gives the book of 1 all that can hang on a book: what `decided` gives, its
/// own file, a section and a question with an answer and a memory.
async fn furnished(store: &dyn Store) -> Result<(Video, Question), Why> {
    let video = decided(store, 1).await?;
    let book = samples::book(1);
    let file = Arc::from(*b"%PDF");
    store.put_file(&mine(), &book.hash, file).await?;
    let section = StoredSection {
        title: "a".to_owned(),
        level: 0,
        role: SectionRole::Chapter,
        start: Place {
            page: PageIndex::new(0),
            character: 0,
        },
    };
    store.set_sections(&mine(), book.id, &[section]).await?;
    let question = Question {
        book: Some(book.id),
        ..samples::question(1)
    };
    save_answered(store, &question, 0).await?;
    Ok((video, question))
}

async fn a_removed_book_takes_all_of_it_along(store: Arc<dyn Store>) -> Outcome {
    let (video, question) = furnished(&*store).await?;
    let second = second_book(&*store).await?;
    let book = samples::book(1);
    store.remove_book(&mine(), book.id).await?;
    equal(store.books(&mine()).await?, vec![second], "the other stays")?;
    equal(
        store.question(&mine(), question.id).await?,
        None,
        "question",
    )?;
    equal(store.due(&mine(), at(0), 9).await?, Vec::new(), "due")?;
    equal(store.video(&mine(), video.id).await?, None, "the video")?;
    let marks = store.marks(&mine(), book.id).await;
    refused(marks, &StoreError::NotFound, "its marks")?;
    for hash in [book.hash, video.hash] {
        let file = store.file(&mine(), &hash).await;
        refused(file, &StoreError::NotFound, "a file of it")?;
    }
    let again = store.remove_book(&mine(), book.id).await;
    refused(again, &StoreError::NotFound, "removing it again")
}

async fn a_removed_book_can_be_added_as_new(store: Arc<dyn Store>) -> Outcome {
    let (video, question) = furnished(&*store).await?;
    let book = samples::book(1);
    store.remove_book(&mine(), book.id).await?;
    store.add_book(&mine(), &book, &[], &[]).await?;
    equal(
        store.sections(&mine(), book.id).await?,
        Vec::new(),
        "sections",
    )?;
    equal(
        standing(&*store).await?,
        Vec::new(),
        "no mark, also removed",
    )?;
    equal(store.videos(&mine(), book.id).await?, Vec::new(), "videos")?;
    store.add_video(&mine(), &video, &[]).await?;
    no_pages(&*store, &video).await?;
    let questions = std::slice::from_ref(&question);
    store.add_questions(&mine(), questions, &[]).await?;
    equal(store.memory(&mine(), question.id).await?, None, "memory")?;
    let answers = store.answers(&mine(), question.id).await?;
    equal(answers, Vec::new(), "answers")
}

async fn only_the_owner_removes_a_book(store: Arc<dyn Store>) -> Outcome {
    let (video, question) = furnished(&*store).await?;
    let removed = store.remove_book(&other(), video.book).await;
    refused(removed, &StoreError::NotFound, "my book")?;
    let kept = store.question(&mine(), question.id).await?;
    equal(kept, Some(question), "mine")?;
    equal(store.video(&mine(), video.id).await?, Some(video), "video")
}

async fn a_removed_book_leaves_the_questions_of_others(store: Arc<dyn Store>) -> Outcome {
    let (video, question) = furnished(&*store).await?;
    let theirs = Question {
        id: samples::id(2),
        ..question
    };
    let questions = std::slice::from_ref(&theirs);
    store.add_questions(&other(), questions, &[]).await?;
    let answer = samples::answer(2, theirs.id);
    store.record_answer(&other(), &answer, None).await?;
    store.remove_book(&mine(), video.book).await?;
    let answers = store.answers(&other(), theirs.id).await?;
    equal(answers, vec![answer], "their answers")?;
    let kept = store.question(&other(), theirs.id).await?;
    equal(kept, Some(theirs), "their question")
}
