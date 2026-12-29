use dioxus::prelude::*;

/// Gives an element the focus as it appears.
pub(crate) async fn take_focus(mounted: MountedEvent) {
    drop(mounted.set_focus(true).await);
}
