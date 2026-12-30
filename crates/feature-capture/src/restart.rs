use std::fs;

use gateway_store::StoreError;

use crate::capture::Capture;

impl Capture {
    /// To be called once when the program starts, before the first
    /// [`Capture::run_next`], and only by a program that knows no other one
    /// works on the database. Jobs that a program which ended had taken wait
    /// again, and the files it left half written are removed.
    pub async fn take_over(&self) -> Result<(), StoreError> {
        self.remove_partial_files();
        self.parts.jobs.release_claims().await
    }

    fn remove_partial_files(&self) {
        let Ok(entries) = fs::read_dir(&self.parts.folder) else {
            return;
        };
        for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
            let name = path.file_name().and_then(|name| name.to_str());
            let partial =
                name.is_some_and(|name| name.starts_with("upload-") || name.ends_with(".part"));
            if partial {
                let _gone = fs::remove_file(path);
            }
        }
    }
}
