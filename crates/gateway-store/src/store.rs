use crate::{JobStore, LibraryStore, StudyStore};

/// One database that keeps everything. A feature takes only the part it needs,
/// by upcasting to that trait.
pub trait Store: LibraryStore + StudyStore + JobStore {}

impl<T: LibraryStore + StudyStore + JobStore> Store for T {}
