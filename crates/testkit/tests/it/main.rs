mod faulty_books;
mod faulty_marks;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use contract::{BookId, JobId, Memory, PageIndex, QuestionId, Scope, Timestamp};
use gateway_store::{
    Answer, Claim, ContentHash, Drawn, FileStore, Job, JobState, JobStore, LibraryStore, NewJob,
    Part, PlacedQuestion, Question, QuestionState, Store, StoreError, StudyStore, Taken, Wanted,
};
use testkit::{FailedCases, MemoryStore, check_store, run, samples};

fn at(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis)
}

#[test]
fn keeps_a_book_for_its_learner_only() {
    let store = MemoryStore::default();
    let (mine, other) = (samples::scope(1), samples::scope(2));
    let book = samples::book(1);
    run(store.add_book(&mine, &book, &[samples::page(0, "one")], &[])).unwrap();

    assert_eq!(run(store.book(&mine, book.id)).unwrap(), Some(book.clone()));
    assert_eq!(run(store.book(&other, book.id)).unwrap(), None);
    assert_eq!(
        run(store.page(&mine, book.id, PageIndex::new(0))).unwrap(),
        samples::page(0, "one")
    );
}

#[test]
fn a_refused_call_changes_nothing() {
    let store = MemoryStore::default();
    let scope = samples::scope(1);
    let book = samples::book(1);
    let pages = [samples::page(0, "one"), samples::page(0, "two")];

    let refused = run(store.add_book(&scope, &book, &pages, &[samples::job(1)]));

    assert_eq!(refused, Err(StoreError::Duplicate));
    assert_eq!(run(store.books(&scope)).unwrap(), []);
    assert_eq!(run(store.jobs(&scope)).unwrap(), []);
}

#[test]
fn takes_and_finishes_a_job() {
    let store = MemoryStore::default();
    let scope = samples::scope(1);
    let wanted = Wanted {
        events: true,
        kinds: Vec::new(),
    };
    run(store.add_jobs(&scope, &[samples::job(1)])).unwrap();

    let taken = run(store.take(&wanted, at(10), at(20))).unwrap().unwrap();
    run(store.finish(taken.claim, &[])).unwrap();

    assert_eq!(run(store.jobs(&scope)).unwrap()[0].state, JobState::Done);
}

#[test]
fn asks_a_new_question() {
    let store = MemoryStore::default();
    let scope = samples::scope(1);
    let question = samples::question(1);
    run(store.add_questions(&scope, std::slice::from_ref(&question), &[])).unwrap();
    let answer = samples::answer(1, question.id);

    run(store.record_answer(&scope, &answer, None)).unwrap();

    assert_eq!(
        run(store.due(&scope, at(0), 10)).unwrap(),
        std::slice::from_ref(&question)
    );
    assert_eq!(run(store.answers(&scope, question.id)).unwrap(), [answer]);
}

#[test]
fn makes_one_id_for_each_number() {
    let id = samples::id::<contract::kind::Book>(u128::MAX - 1);

    assert_eq!(id.uuid().as_u128(), u128::MAX - 1);
}

#[test]
#[should_panic(expected = "waits for something")]
fn run_refuses_a_future_that_waits() {
    run(std::future::pending::<()>());
}

/// The one thing a `Faulty` store gets wrong.
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    MixedLearners,
    DroppedAnnounce,
    MemoryTurnedBack,
    AttemptNotCounted,
    OldClaimAfterRetry,
    WrongOrder,
    BeforeNotAtOrBefore,
    ExpiresLate,
    PanicOnBooks,
}

/// What a faulty store remembers next to the real one.
#[derive(Default)]
struct Shadow {
    memories: BTreeMap<QuestionId, Memory>,
    turns: BTreeMap<JobId, u32>,
    retried: BTreeSet<JobId>,
}

struct Faulty {
    real: MemoryStore,
    fault: Fault,
    shadow: Mutex<Shadow>,
}

impl Faulty {
    fn new(fault: Fault) -> Self {
        Self {
            real: MemoryStore::default(),
            fault,
            shadow: Mutex::default(),
        }
    }

    fn shadow(&self) -> MutexGuard<'_, Shadow> {
        self.shadow.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn scope(&self, scope: &Scope) -> Scope {
        match self.fault {
            Fault::MixedLearners => samples::scope(1),
            _ => *scope,
        }
    }

    fn announced<'a>(&self, announce: &'a [NewJob]) -> &'a [NewJob] {
        match self.fault {
            Fault::DroppedAnnounce => &[],
            _ => announce,
        }
    }

    fn now(&self, now: Timestamp) -> Timestamp {
        match self.fault {
            Fault::BeforeNotAtOrBefore => at(now.as_millis() - 1),
            _ => now,
        }
    }

    fn until(&self, until: Timestamp) -> Timestamp {
        match self.fault {
            Fault::ExpiresLate => at(until.as_millis() + 1),
            _ => until,
        }
    }

    fn listed<T>(&self, mut list: Vec<T>) -> Vec<T> {
        if self.fault == Fault::WrongOrder {
            list.reverse();
        }
        list
    }

    fn counted(&self, mut job: Job) -> Job {
        if self.fault == Fault::AttemptNotCounted {
            job.attempts = job.attempts.saturating_sub(1);
        }
        job
    }

    fn claim(&self, claim: Claim) -> Claim {
        let shadow = self.shadow();
        let forgotten =
            self.fault == Fault::OldClaimAfterRetry && shadow.retried.contains(&claim.job);
        match shadow.turns.get(&claim.job) {
            Some(&turn) if forgotten => Claim { turn, ..claim },
            _ => claim,
        }
    }
}

#[async_trait]
impl StudyStore for Faulty {
    async fn add_questions(
        &self,
        scope: &Scope,
        questions: &[Question],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        let announce = self.announced(announce);
        self.real
            .add_questions(&self.scope(scope), questions, announce)
            .await
    }

    async fn question(
        &self,
        scope: &Scope,
        id: QuestionId,
    ) -> Result<Option<Question>, StoreError> {
        self.real.question(&self.scope(scope), id).await
    }

    async fn questions(&self, scope: &Scope, book: BookId) -> Result<Vec<Question>, StoreError> {
        let questions = self.real.questions(&self.scope(scope), book).await?;
        Ok(self.listed(questions))
    }

    async fn question_places(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<PlacedQuestion>, StoreError> {
        self.real.question_places(&self.scope(scope), book).await
    }

    async fn set_state(
        &self,
        scope: &Scope,
        id: QuestionId,
        state: QuestionState,
    ) -> Result<(), StoreError> {
        self.real.set_state(&self.scope(scope), id, state).await
    }

    async fn due(
        &self,
        scope: &Scope,
        now: Timestamp,
        limit: u32,
    ) -> Result<Vec<Question>, StoreError> {
        let now = self.now(now);
        let due = self.real.due(&self.scope(scope), now, limit).await?;
        Ok(self.listed(due))
    }

    async fn round(
        &self,
        scope: &Scope,
        chosen: &[Part],
        now: Timestamp,
        limit: u32,
    ) -> Result<Drawn, StoreError> {
        let (scope, now) = (self.scope(scope), self.now(now));
        let drawn = self.real.round(&scope, chosen, now, limit).await?;
        Ok(Drawn {
            questions: self.listed(drawn.questions),
            ..drawn
        })
    }

    async fn memory(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Option<Memory>, StoreError> {
        let memory = self.real.memory(&self.scope(scope), question).await?;
        Ok(self.shadow().memories.get(&question).copied().or(memory))
    }

    async fn record_answer(
        &self,
        scope: &Scope,
        answer: &Answer,
        memory: Option<Memory>,
    ) -> Result<(), StoreError> {
        self.real
            .record_answer(&self.scope(scope), answer, memory)
            .await?;
        let turned_back = memory.filter(|_| self.fault == Fault::MemoryTurnedBack);
        if let Some(memory) = turned_back {
            self.shadow().memories.insert(answer.question, memory);
        }
        Ok(())
    }

    async fn answers(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Vec<Answer>, StoreError> {
        let answers = self.real.answers(&self.scope(scope), question).await?;
        Ok(self.listed(answers))
    }
}

#[async_trait]
impl FileStore for Faulty {
    async fn put_file(
        &self,
        scope: &Scope,
        hash: &ContentHash,
        bytes: Arc<[u8]>,
    ) -> Result<(), StoreError> {
        self.real.put_file(&self.scope(scope), hash, bytes).await
    }

    async fn file(&self, scope: &Scope, hash: &ContentHash) -> Result<Arc<[u8]>, StoreError> {
        self.real.file(&self.scope(scope), hash).await
    }
}

#[async_trait]
impl JobStore for Faulty {
    async fn add_jobs(&self, scope: &Scope, jobs: &[NewJob]) -> Result<Vec<JobId>, StoreError> {
        self.real.add_jobs(&self.scope(scope), jobs).await
    }

    async fn take(
        &self,
        wanted: &Wanted,
        now: Timestamp,
        until: Timestamp,
    ) -> Result<Option<Taken>, StoreError> {
        let (now, until) = (self.now(now), self.until(until));
        let taken = self.real.take(wanted, now, until).await?;
        Ok(taken.map(|Taken { job, claim }| {
            self.shadow().turns.insert(claim.job, claim.turn);
            Taken {
                job: self.counted(job),
                claim,
            }
        }))
    }

    async fn release_claims(&self) -> Result<(), StoreError> {
        self.real.release_claims().await
    }

    async fn save_progress(
        &self,
        claim: Claim,
        progress: &str,
        until: Timestamp,
    ) -> Result<(), StoreError> {
        let (claim, until) = (self.claim(claim), self.until(until));
        self.real.save_progress(claim, progress, until).await
    }

    async fn finish(&self, claim: Claim, follow_ups: &[NewJob]) -> Result<(), StoreError> {
        self.real.finish(self.claim(claim), follow_ups).await
    }

    async fn fail(
        &self,
        claim: Claim,
        message: &str,
        retry_at: Timestamp,
    ) -> Result<(), StoreError> {
        self.real.fail(self.claim(claim), message, retry_at).await
    }

    async fn retry(&self, scope: &Scope, id: JobId) -> Result<(), StoreError> {
        self.real.retry(&self.scope(scope), id).await?;
        self.shadow().retried.insert(id);
        Ok(())
    }

    async fn cancel(&self, scope: &Scope, id: JobId) -> Result<(), StoreError> {
        self.real.cancel(&self.scope(scope), id).await
    }

    async fn jobs(&self, scope: &Scope) -> Result<Vec<Job>, StoreError> {
        let jobs = self.real.jobs(&self.scope(scope)).await?;
        let jobs = jobs.into_iter().map(|job| self.counted(job)).collect();
        Ok(self.listed(jobs))
    }
}

#[test]
fn the_store_in_memory_passes_every_case() {
    let open = async || Arc::new(MemoryStore::default()) as Arc<dyn Store>;

    run(check_store(open)).unwrap();
}

fn assert_caught(fault: Fault, cases: &[&str]) {
    let open = async move || Arc::new(Faulty::new(fault)) as Arc<dyn Store>;
    let FailedCases(failed) = run(check_store(open))
        .err()
        .unwrap_or(FailedCases(Vec::new()));
    let names: Vec<_> = failed.iter().map(|case| case.name).collect();
    let missed: Vec<_> = cases.iter().filter(|case| !names.contains(case)).collect();

    assert!(
        missed.is_empty(),
        "not caught by {missed:?}, only {names:?}"
    );
}

#[test]
fn mixed_up_learners_are_caught() {
    assert_caught(
        Fault::MixedLearners,
        &[
            "another_learners_book_is_unknown",
            "another_learners_question_is_unknown",
            "only_the_questions_of_the_book_are_listed",
            "another_learners_file_is_not_found",
            "another_learners_video_is_unknown",
            "another_learners_marks_are_unknown",
            "only_the_owner_removes_a_video",
            "only_the_owner_removes_a_book",
            "a_question_names_only_a_mark_of_its_book",
            "keys_are_unique_for_one_learner_only",
        ],
    );
}

#[test]
fn dropped_announced_jobs_are_caught() {
    assert_caught(
        Fault::DroppedAnnounce,
        &[
            "a_book_and_a_question_are_saved_with_their_jobs",
            "a_video_is_saved_once_with_its_jobs",
        ],
    );
}

#[test]
fn a_memory_turned_back_is_caught() {
    assert_caught(
        Fault::MemoryTurnedBack,
        &["an_old_answer_repeated_cannot_turn_memory_back"],
    );
}

#[test]
fn an_attempt_not_counted_is_caught() {
    assert_caught(
        Fault::AttemptNotCounted,
        &["take_marks_the_job_running_and_counts_the_attempt"],
    );
}

#[test]
fn an_old_claim_accepted_after_retry_is_caught() {
    assert_caught(
        Fault::OldClaimAfterRetry,
        &["a_claim_stays_lost_after_retry"],
    );
}

#[test]
fn a_wrong_order_is_caught() {
    assert_caught(
        Fault::WrongOrder,
        &[
            "books_are_listed_by_added_then_id",
            "a_books_questions_come_back_in_every_state_by_id",
            "answers_are_listed_by_time_then_id",
            "due_lists_the_oldest_due_first_and_then_new_questions_by_id",
            "jobs_lists_every_state_by_ready_then_id",
        ],
    );
}

#[test]
fn before_instead_of_at_or_before_is_caught() {
    assert_caught(
        Fault::BeforeNotAtOrBefore,
        &[
            "a_question_is_due_at_the_exact_moment",
            "a_job_is_ready_at_the_exact_moment",
        ],
    );
}

#[test]
fn a_time_that_runs_out_late_is_caught() {
    assert_caught(
        Fault::ExpiresLate,
        &["a_job_whose_time_is_up_is_taken_again"],
    );
}

#[test]
fn a_panic_fails_its_case_and_the_run_goes_on() {
    assert_caught(
        Fault::PanicOnBooks,
        &[
            "a_book_and_its_pages_read_back",
            "jobs_lists_every_state_by_ready_then_id",
        ],
    );
}
