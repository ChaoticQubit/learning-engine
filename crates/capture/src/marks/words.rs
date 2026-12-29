use std::ops::Range;

/// Words of a page, as unbroken stretches in page order.
#[derive(Clone)]
pub(crate) struct Words(pub(crate) Vec<Range<u32>>);

/// Marked words of a page and how sure their mark is, from 0 to 1.
pub(crate) type Run = (Words, f32);

impl Words {
    /// The stretches that word numbers in rising order form.
    pub(crate) fn of(numbers: impl Iterator<Item = u32>) -> Self {
        let mut stretches: Vec<Range<u32>> = Vec::new();
        for number in numbers {
            match stretches.last_mut() {
                Some(last) if last.end == number => last.end = number + 1,
                _ => stretches.push(number..number + 1),
            }
        }
        Self(stretches)
    }

    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        self.0.iter().flat_map(Clone::clone)
    }

    pub(crate) fn contains(&self, number: u32) -> bool {
        self.0.iter().any(|stretch| stretch.contains(&number))
    }

    pub(crate) fn first(&self) -> u32 {
        self.0.first().map_or(0, |stretch| stretch.start)
    }

    pub(crate) fn count(&self) -> u32 {
        self.0.iter().map(|s| s.end - s.start).sum()
    }

    pub(crate) fn shared(&self, other: &Self) -> u32 {
        let numbers = self.numbers().filter(|&number| other.contains(number));
        numbers.map(|_| 1).sum()
    }

    pub(crate) fn union(&self, other: &Self) -> Self {
        let mut numbers: Vec<u32> = self.numbers().chain(other.numbers()).collect();
        numbers.sort_unstable();
        numbers.dedup();
        Self::of(numbers.into_iter())
    }
}
