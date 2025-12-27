//! Spans from a source file.

use std::{fmt::Display, path::Path};

use crate::ctx::{Ctx, FileRef};

/// 1-based.
fn byte_index_to_line(contents: &str, byte_index: u32) -> usize {
    contents[..(byte_index as usize).min(contents.len() - 1)]
        .bytes()
        .filter(|&b| b == b'\n')
        .count()
        + 1
}

/// 1-based.
fn byte_index_to_col(contents: &str, byte_index: u32) -> usize {
    let start_of_line = contents[..(byte_index as usize).min(contents.len() - 1) as usize]
        .rfind('\n')
        .map(|i| i + 1)
        .unwrap_or(0);

    contents[start_of_line..(byte_index as usize).min(contents.len() - 1) as usize]
        .encode_utf16()
        .count()
        + 1
}

/// A span across a region of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    file: FileRef,
    start_byte: u32,
    end_byte: Option<u32>,
}

struct FormattingSpan<'a> {
    span: Span,
    ctx: &'a Ctx,
    display_byte_idx: bool,
}

impl Display for FormattingSpan<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let path = self.span.path(self.ctx);
        let start = self.span.start(self.ctx);
        let end = self.span.end(self.ctx);

        f.write_fmt(format_args!(
            "{}:{}:{}{}{}",
            path.display(),
            start.0,
            start.1,
            if self.display_byte_idx {
                format!(" (byte {})", self.span.start_byte)
            } else {
                String::new()
            },
            if let Some(end) = end {
                if start != end {
                    format!(
                        " to {}:{}:{}{}",
                        path.display(),
                        end.0,
                        end.1,
                        if self.display_byte_idx {
                            format!(" (byte {})", self.span.end_byte.unwrap())
                        } else {
                            String::new()
                        }
                    )
                } else {
                    String::new()
                }
            } else {
                "..".to_string()
            }
        ))
    }
}

impl Span {
    /// Create a new span. Half-open if end_byte is None.
    pub const fn new(file: FileRef, start_byte: u32, end_byte: Option<u32>) -> Self {
        assert!(end_byte.is_none() || end_byte.unwrap() >= start_byte);
        Self {
            file,
            start_byte,
            end_byte,
        }
    }
    /// Conjoin the two spans into the smallest one that encloses both. If
    /// either is half-open, the returned span is half-open.
    pub fn conjoin(self, other: Self) -> Self {
        assert_eq!(self.file, other.file);
        Self {
            file: self.file,
            start_byte: self.start_byte.min(other.start_byte),
            end_byte: match (self.end_byte, other.end_byte) {
                (Some(a), Some(b)) => Some(a.max(b)),
                _ => None,
            },
        }
    }
    /// Make a formattable span.
    pub const fn format<'a>(self, ctx: &'a Ctx, display_byte_idx: bool) -> impl Display {
        FormattingSpan {
            span: self,
            ctx,
            display_byte_idx,
        }
    }
    /// The starting byte of the span.
    pub const fn start_byte(&self) -> u32 {
        self.start_byte
    }
    /// The ending byte of the span.
    pub const fn end_byte(&self) -> Option<u32> {
        self.end_byte
    }
    /// The starting location in (line, col).
    pub fn start(&self, ctx: &Ctx) -> (usize, usize) {
        let contents = ctx.get_file_content(self.file);
        (
            byte_index_to_line(contents, self.start_byte),
            byte_index_to_col(contents, self.start_byte),
        )
    }
    /// The ending location in (line, col).
    pub fn end(&self, ctx: &Ctx) -> Option<(usize, usize)> {
        let contents = ctx.get_file_content(self.file);
        Some((
            byte_index_to_line(contents, self.end_byte?),
            byte_index_to_col(contents, self.end_byte?),
        ))
    }
    /// The reference to the file.
    pub const fn file(&self) -> FileRef {
        self.file
    }
    /// The path of the file. Convenience method for
    /// `ctx.get_file(span.file())`.
    pub fn path<'a>(&self, ctx: &'a Ctx) -> &'a Path {
        ctx.get_file(self.file)
    }
}
