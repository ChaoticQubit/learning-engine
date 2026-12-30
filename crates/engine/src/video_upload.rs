use feature_capture::Upload;
use tokio::task::spawn_blocking;

use crate::EngineError;

/// The file of a video while it arrives. Dropped before it is added, it leaves
/// nothing behind.
pub struct VideoUpload(pub(crate) Upload);

impl VideoUpload {
    /// Takes the next bytes of the file.
    pub async fn write<B>(self, bytes: B) -> Result<Self, EngineError>
    where
        B: AsRef<[u8]> + Send + 'static,
    {
        let mut upload = self.0;
        let written = spawn_blocking(move || {
            upload.write(bytes.as_ref())?;
            Ok::<_, EngineError>(Self(upload))
        });
        written.await.map_err(|_| EngineError::internal())?
    }
}
