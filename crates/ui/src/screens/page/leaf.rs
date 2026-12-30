use contract::PageView;

/// One page as loaded.
pub(crate) struct Loaded {
    pub(crate) view: PageView,
    pub(crate) picture: Vec<u8>,
}

/// A loaded page never changes, so only the same one is equal to it.
impl PartialEq for Loaded {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
