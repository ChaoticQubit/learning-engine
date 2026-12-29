use std::fmt;

/// Whether a problem fails the check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

/// One thing a rule found, at a line of a file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    pub path: String,
    pub line: usize,
    pub rule: &'static str,
    pub message: String,
    pub severity: Severity,
}

impl Problem {
    pub(super) fn error(rule: &'static str, path: &str, line: usize, message: String) -> Self {
        Self {
            path: path.to_owned(),
            line,
            rule,
            message,
            severity: Severity::Error,
        }
    }

    pub(super) fn into_warning(mut self) -> Self {
        self.severity = Severity::Warning;
        self
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = match self.severity {
            Severity::Error => "",
            Severity::Warning => "warning: ",
        };
        let Self {
            path, line, rule, ..
        } = self;
        write!(f, "{path}:{line}: {rule}: {mark}{}", self.message)
    }
}
