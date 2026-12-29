use crate::{FileStore, JobStore, LibraryStore, StudyStore};

/// One database that keeps everything. A feature takes only the part it needs,
/// by upcasting to that trait.
pub trait Store: LibraryStore + StudyStore + JobStore + FileStore {}

impl<T: LibraryStore + StudyStore + JobStore + FileStore> Store for T {}
