use super::claim::{FEWEST_LINES, Seen};
use super::reach::Graphs;
use super::words::wording;
use super::{Drawing, LineQuestion};
use crate::question::{Language, offered};

impl Drawing {
    /// Whether a question, maybe stored long ago, still follows from this
    /// drawing: the right option is right, every other one is wrong, and its
    /// ways are still drawn.
    pub fn check(&self, question: &LineQuestion) -> bool {
        !self.loose() && self.borne_out(question).is_some()
    }

    /// Panics when [`Drawing::check`] says no.
    pub fn must_follow(&self, question: &LineQuestion) {
        assert!(
            self.check(question),
            "a question does not follow from the drawing: {question:?}"
        );
    }

    fn place(&self, name: &str) -> Option<usize> {
        self.parts().iter().position(|part| part.name == name)
    }

    fn borne_out(&self, question: &LineQuestion) -> Option<()> {
        let proof = &question.proof;
        let options: Vec<usize> = question
            .options
            .iter()
            .map(|name| self.place(name))
            .collect::<Option<_>>()?;
        let shaped =
            offered(&question.options, question.right) && proof.ways.len() == options.len();
        let (from, other) = (self.place(&proof.from)?, self.place(&proof.other)?);
        let graphs = Graphs::of(self);
        let worded = Language::ALL.iter().any(|language| {
            let names = [proof.from.as_str(), &proof.other];
            question.wording == wording(*language, question.kind, names, graphs.arrows)
        });
        (shaped && worded).then_some(())?;
        let seen = Seen::from(self, &graphs, from);
        let right = options[question.right];
        (seen.lines(question.kind, other, right)? >= FEWEST_LINES).then_some(())?;
        let decided = options.iter().zip(&proof.ways).all(|(&option, way)| {
            let right = option == right;
            seen.verdict(question.kind, other, option) == Some(right)
                && self.drawn(
                    &graphs,
                    way,
                    from,
                    seen.shown(question.kind, other, option, right),
                )
        });
        decided.then_some(())
    }

    fn drawn(
        &self,
        graphs: &Graphs,
        way: &[String],
        from: usize,
        (to, cut): (usize, Option<usize>),
    ) -> bool {
        let Some(way) = way
            .iter()
            .map(|name| self.place(name))
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        way.first() == Some(&from)
            && way.last() == Some(&to)
            && way.iter().all(|&at| Some(at) != cut)
            && way
                .windows(2)
                .all(|step| graphs.sure[step[0]].contains(&step[1]))
    }
}
