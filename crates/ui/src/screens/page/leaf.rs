use contract::PageView;

/// One page as loaded, with the picture side it was asked for.
pub(crate) struct Loaded {
    pub(crate) view: PageView,
    pub(crate) picture: Vec<u8>,
    pub(crate) side: u32,
}

/// A loaded page never changes, so only the same one is equal to it.
impl PartialEq for Loaded {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
