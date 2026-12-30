use crate::{FileStore, JobStore, LibraryStore, MarkStore, StudyStore};

/// One database that keeps everything. A feature takes only the part it needs,
/// by upcasting to that trait.
pub trait Store: LibraryStore + StudyStore + JobStore + FileStore + MarkStore {}

impl<T: LibraryStore + StudyStore + JobStore + FileStore + MarkStore> Store for T {}
