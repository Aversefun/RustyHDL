//! Generated diagnostics.

use std::error::Error;
use std::fmt::{Debug, Display};

use crate::ctx::Ctx;
use crate::span::Span;

/// The level of a diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    /// Warning. Doesn't abort compilation, but the user should take action.
    Warn,
    /// Error that prevents compilation after this stage, but other errors in
    /// this stage can still be checked. After this stage of compilation the
    /// compiler will stop compiling.
    Error,
    /// Unrecoverable error, abort compilation now.
    FatalNow,
    /// A bug in the compiler. FatalNow.
    CompilerBug,
}

impl Level {
    /// Whether this level is eventually fatal.
    pub fn is_fatal(self) -> bool {
        matches!(self, Level::Error | Level::FatalNow | Level::CompilerBug)
    }
    /// Whether this level aborts right now.
    pub fn aborts_immediately(self) -> bool {
        matches!(self, Level::FatalNow | Level::CompilerBug)
    }
}

impl Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Level::Warn => f.write_str("warn"),
            Level::Error => f.write_str("error"),
            Level::FatalNow => f.write_str("fatal"),
            Level::CompilerBug => f.write_str("COMPILER BUG"),
        }
    }
}

/// A diagnostic from the compiler.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Diagnostic {
    /// How severe this diagnostic is.
    pub level: Level,
    /// The issue as a user-readable string.
    pub issue: String,
    /// Help for how to possibly fix the diagnostic.
    pub help: Option<Vec<(String, Option<Span>)>>,
    /// The location of the diagnostic.
    pub loc: Option<Span>,
    /// The source parser.
    pub source: Option<String>,
}

impl Diagnostic {
    /// Make a formattable diagnostic.
    pub fn format<'a>(self, ctx: &'a Ctx) -> impl Display {
        FormattableDiagnostic { diag: self, ctx }
    }
}

struct FormattableDiagnostic<'a> {
    diag: Diagnostic,
    ctx: &'a Ctx,
}

impl Debug for FormattableDiagnostic<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "{}: {}{}{}{}",
            self.diag.level,
            self.diag.issue,
            if let Some(helps) = &self.diag.help {
                let mut out = String::new();
                for (help, span) in helps {
                    out.push_str(&format!(
                        " ({help}{})",
                        if let Some(span) = span {
                            format!(" @ {}", span.format(self.ctx, true))
                        } else {
                            String::new()
                        }
                    ));
                }
                out
            } else {
                String::new()
            },
            if let Some(span) = self.diag.loc {
                format!(" @ {}", span.format(self.ctx, true))
            } else {
                String::new()
            },
            if let Some(source) = &self.diag.source {
                format!(" (from compiler at {source})")
            } else {
                String::new()
            },
        ))
    }
}

impl Display for FormattableDiagnostic<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(self, f)
    }
}

impl Error for FormattableDiagnostic<'_> {}
