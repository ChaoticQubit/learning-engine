use std::collections::HashSet;

use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::object::{Array, Dict, MaybeRef, ObjRef, Object};

/// The most nodes of a tree that are looked at.
const MOST_NODES: usize = 20_000;

/// Gives `take` each key and value listed under `list` in the name or number
/// tree of `root`, at most `most` of them, each node once. The limits the nodes
/// state are not trusted, so the whole tree is read.
pub(crate) fn pairs<'a>(
    pdf: &'a Pdf,
    root: Dict<'a>,
    list: &[u8],
    most: usize,
    mut take: impl FnMut(MaybeRef<Object<'a>>, MaybeRef<Object<'a>>),
) {
    let mut tree = Tree {
        pdf,
        waiting: vec![MaybeRef::NotRef(root)],
        seen: HashSet::new(),
        looked: 1,
    };
    let mut left = most;
    while left > 0
        && let Some(node) = tree.next()
    {
        if let Some(listed) = node.get::<Array<'a>>(list) {
            let mut items = listed.raw_iter();
            while left > 0
                && let (Some(key), Some(value)) = (items.next(), items.next())
            {
                left -= 1;
                take(key, value);
            }
        }
        tree.queue_kids(&node);
    }
}

struct Tree<'a> {
    pdf: &'a Pdf,
    waiting: Vec<MaybeRef<Dict<'a>>>,
    seen: HashSet<ObjRef>,
    looked: usize,
}

impl<'a> Tree<'a> {
    fn next(&mut self) -> Option<Dict<'a>> {
        loop {
            let node = match self.waiting.pop()? {
                MaybeRef::NotRef(node) => Some(node),
                MaybeRef::Ref(at) => self.first_time(at),
            };
            if node.is_some() {
                return node;
            }
        }
    }

    /// The node at `at`, unless it was taken before.
    fn first_time(&mut self, at: ObjRef) -> Option<Dict<'a>> {
        let new = self.seen.insert(at);
        new.then(|| self.pdf.xref().get(at.into()))?
    }

    fn queue_kids(&mut self, node: &Dict<'a>) {
        let Some(kids) = node.get::<Array<'a>>(b"Kids") else {
            return;
        };
        let first = self.waiting.len();
        for kid in kids.raw_iter().take(MOST_NODES - self.looked) {
            self.looked += 1;
            match kid {
                MaybeRef::Ref(at) => self.waiting.push(MaybeRef::Ref(at)),
                MaybeRef::NotRef(kid) => {
                    self.waiting.extend(kid.into_dict().map(MaybeRef::NotRef));
                }
            }
        }
        self.waiting[first..].reverse();
    }
}
