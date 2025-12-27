//! Parsing from a token stream.

use std::{
    convert::Infallible,
    ops::{FromResidual, Try},
};

use crate::{
    ctx::FileRef,
    diags::{Diagnostic, Level},
    parsing::tokens::{
        And, Caret, CloseBrace, CloseBracket, CloseParen, Eq, EqEq, Gt, Ident, KwClock, KwIn,
        KwOut, KwReg, KwWire, Lt, Minus, Not, OpenBrace, OpenBracket, OpenParen, Or, Plus, Slash,
        Star, Token, TokenRaw, TokenStream, TokenT,
    },
    span::Span,
};

macro_rules! expect_some {
    (peek $stream:ident @ $file:expr) => {{
        let stream: &mut TokenStream = $stream;
        let file: FileRef = $file;

        let next: Option<Token> = stream.peek();
        if let Some(next) = next {
            next
        } else {
            return ParsingResult::FatalErr(vec![Diagnostic {
                level: Level::FatalNow,
                issue: "unexpected EOF".to_string(),
                help: None,
                loc: Some(Span::new(
                    file,
                    stream.current_byte_loc_res()?.0.unwrap(),
                    Some(stream.current_byte_loc_res()?.0.unwrap() + 1),
                )),
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            }]);
        }
    }};
    (consume $stream:ident @ $file:expr) => {{
        let stream: &mut TokenStream = $stream;
        let file: FileRef = $file;

        let next: Option<Token> = stream.next();
        if let Some(next) = next {
            next
        } else {
            return ParsingResult::FatalErr(vec![Diagnostic {
                level: Level::FatalNow,
                issue: "unexpected EOF".to_string(),
                help: None,
                loc: Some(Span::new(
                    file,
                    stream.current_byte_loc_res()?.0.unwrap(),
                    Some(stream.current_byte_loc_res()?.0.unwrap() + 1),
                )),
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            }]);
        }
    }};
}

macro_rules! try_or_append {
    ($diags:expr, $res:expr) => {{
        let (val, mut temp_diags) = ($res).add_diags(&$diags)?;
        $diags.append(&mut temp_diags);
        val
    }};
}

macro_rules! needs {
    ($res:expr) => {{
        let tok = ($res)?;
        if let Some(token) = tok.0 {
            token
        } else {
            return ParsingResult::FatalErr(tok.1);
        }
    }};
}

macro_rules! unwrap_tok_inner {
    ($tok:expr => $pat:path) => {
        match $tok.value {
            $pat(v) => v,
            _ => unreachable!(),
        }
    };
}

macro_rules! expect_tok {
    ($type:ident $stream:ident @ $file:expr => $tok:pat) => {
        expect_tok!($type $stream @ $file => $tok = ([]))
    };
    ($type:ident $stream:ident @ $file:expr => $tok:pat = ($diags:expr)) => {
        {
            let next = expect_some!($type $stream @ $file);

            let stream: &mut TokenStream = $stream;

            match next.value {
                $tok => ParsingResult::Ok(next, vec![]),
                _ => ParsingResult::FatalErr([&[Diagnostic {
                    level: Level::FatalNow,
                    issue: format!("expected \"{}\", got \"{:?}\"", stringify!($tok), next.value),
                    help: None,
                    loc: Some(Span::new($file, stream.current_byte_loc_res()?.0.unwrap(), stream.next_byte_loc())),
                    source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                }] as &[Diagnostic], &$diags].concat())
            }
        }
    };
}

macro_rules! no_eof {
    ($stream:ident @ $file:expr) => {
        if !$stream.has_more() {
            return ParsingResult::FatalErr(vec![Diagnostic {
                level: Level::FatalNow,
                issue: "unexpected EOF".to_string(),
                help: None,
                loc: Some(Span::new($file, $stream.last_byte_loc(), None)),
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            }]);
        }
    };
}

#[allow(unused_imports, reason = "will be used eventually TM")]
pub(crate) use {expect_some, expect_tok, needs, no_eof, try_or_append, unwrap_tok_inner};

/// A result returned by a parse function.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[must_use]
pub enum ParsingResult<T> {
    /// Success.
    Ok(T, Vec<Diagnostic>),
    /// An error was encountered, but the parser knows that the parse stream has
    /// been moved correctly.
    RecoverableErr(Vec<Diagnostic>),
    /// An error was encountered and the parser has no idea where the parse
    /// stream is. Abort NOW.
    FatalErr(Vec<Diagnostic>),
}

use ParsingResult::{FatalErr, Ok, RecoverableErr};

impl<T> ParsingResult<T> {
    /// Returns a reference to the diagnostics for this.
    #[inline(always)]
    pub fn diags(&self) -> &[Diagnostic] {
        match self {
            Self::Ok(_, diags) | Self::RecoverableErr(diags) | Self::FatalErr(diags) => diags,
        }
    }
    /// Unwrap the Ok variant.
    #[inline(always)]
    #[track_caller]
    pub fn unwrap(self) -> (T, Vec<Diagnostic>) {
        match self {
            Self::Ok(val, diags) => (val, diags),
            _ => panic!(
                "attempted to unwrap a fatal ParsingResult: {:?}",
                self.diags()
            ),
        }
    }
    /// Whether this result is eventually fatal.
    #[inline]
    pub const fn is_fatal(&self) -> bool {
        matches!(self, Self::RecoverableErr(_) | Self::FatalErr(_))
    }
    /// Whether this result is fatal NOW.
    #[inline]
    pub const fn is_fatal_now(&self) -> bool {
        matches!(self, Self::FatalErr(_))
    }
    /// Map `T` to `U`.
    #[inline]
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> ParsingResult<U> {
        match self {
            Self::Ok(v, diags) => Ok(f(v), diags),
            Self::RecoverableErr(diags) => RecoverableErr(diags),
            Self::FatalErr(diags) => FatalErr(diags),
        }
    }
    /// Add the provided diagnostics to the list of diagnostics, whatever
    /// variant it is.
    #[inline]
    pub fn add_diags(self, new_diags: impl AsRef<[Diagnostic]>) -> Self {
        match self {
            Self::Ok(v, diags) => Self::Ok(v, [new_diags.as_ref(), &diags].concat()),
            Self::RecoverableErr(diags) => {
                Self::RecoverableErr([new_diags.as_ref(), &diags].concat())
            }
            Self::FatalErr(diags) => Self::FatalErr([new_diags.as_ref(), &diags].concat()),
        }
    }
}

impl<T> FromResidual<ParsingResult<Infallible>> for ParsingResult<T> {
    fn from_residual(residual: ParsingResult<Infallible>) -> Self {
        Self::FatalErr(match residual {
            FatalErr(v) => v,
            _ => unreachable!(),
        })
    }
}

impl<T> Try for ParsingResult<T> {
    type Output = (Option<T>, Vec<Diagnostic>);
    type Residual = ParsingResult<Infallible>;
    fn branch(self) -> std::ops::ControlFlow<Self::Residual, Self::Output> {
        match self {
            Self::Ok(v, diags) => std::ops::ControlFlow::Continue((Some(v), diags)),
            Self::RecoverableErr(diags) => std::ops::ControlFlow::Continue((None, diags)),
            Self::FatalErr(diags) => std::ops::ControlFlow::Break(FatalErr(diags)),
        }
    }
    fn from_output(output: Self::Output) -> Self {
        match output.0 {
            Some(v) => Self::Ok(v, output.1),
            None => Self::FatalErr(output.1),
        }
    }
}

pub(super) trait TokenItemSealed {}

/// A parseable item that maps to a single token.
#[expect(private_bounds, reason = "sealed trait")]
pub trait TokenItem: TokenItemSealed + Parse {
    /// The token that this item is.
    const TOKEN: TokenRaw;
}

/// Something that can be parsed from tokens.
pub trait Parse: Sized {
    /// Parse from tokens, returning either a successfully parsed item (with
    /// some non-fatal diagnostics) or a diagnostic.
    ///
    /// When this function succeeds (returns `Ok`), it MUST have parsed at least
    /// one token. While unsafe code cannot rely on this invariant, due to this
    /// being a safe function and trait, it is a logic error if parsing suceeds
    /// with zero tokens interpreted and may lead to infinite loops.
    ///
    /// If the function returns `Ok`, then that means that parsing succeeded
    /// and there are no Error or Fatal diagnostics.
    ///
    /// # Errors
    /// If this returns `FatalErr`, parsing has encountered an unrecoverable
    /// error. The token stream may be partially consumed, and no further
    /// parsing should be attempted. There will be at least one
    /// [`Level::FatalNow`](crate::diags::Level::FatalNow) diagnostic in the
    /// diagnostic list.
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self>;
}

/// A punctuated sequence of syntax tree nodes of type `T` separated by
/// separators of type `Sep`.
///
/// Bits and pieces stolen from `syn`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Punctuated<T: Parse, Sep: Parse> {
    inner: Vec<(T, Sep)>,
    last: Option<T>,
}

impl<T: Parse, Sep: Parse> Punctuated<T, Sep> {
    /// Creates an empty punctuated sequence.
    pub const fn new() -> Self {
        Punctuated {
            inner: Vec::new(),
            last: None,
        }
    }

    /// Determines whether this punctuated sequence is empty, meaning it
    /// contains no syntax tree nodes or punctuation.
    pub fn is_empty(&self) -> bool {
        self.inner.len() == 0 && self.last.is_none()
    }

    /// Returns the number of syntax tree nodes in this punctuated sequence.
    ///
    /// This is the number of nodes of type `T`, not counting the punctuation of
    /// type `P`.
    pub fn len(&self) -> usize {
        self.inner.len() + if self.last.is_some() { 1 } else { 0 }
    }

    /// Borrows the first element in this sequence.
    pub fn first(&self) -> Option<&T> {
        self.inner.first().map(|v| &v.0)
    }

    /// Mutably borrows the first element in this sequence.
    pub fn first_mut(&mut self) -> Option<&mut T> {
        self.inner.first_mut().map(|v| &mut v.0)
    }

    /// Borrows the last element in this sequence.
    pub fn last(&self) -> Option<&T> {
        self.last
            .as_ref()
            .or_else(|| self.inner.last().map(|v| &v.0))
    }

    /// Borrows the last seperator in this sequence.
    pub fn last_sep(&self) -> Option<&Sep> {
        self.inner.last().map(|v| &v.1)
    }

    /// Mutably borrows the last element in this sequence.
    pub fn last_mut(&mut self) -> Option<&mut T> {
        self.last.as_mut()
    }

    /// Mutably borrows the last seperator in this sequence.
    pub fn last_sep_mut(&mut self) -> Option<&mut Sep> {
        self.inner.last_mut().map(|v| &mut v.1)
    }

    /// Borrows the element at the given index.
    pub fn get(&self, index: usize) -> Option<&T> {
        if let Some((value, _punct)) = self.inner.get(index) {
            Some(value)
        } else if index == self.inner.len() {
            self.last.as_ref()
        } else {
            None
        }
    }

    /// Mutably borrows the element at the given index.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        let inner_len = self.inner.len();
        if let Some((value, _punct)) = self.inner.get_mut(index) {
            Some(value)
        } else if index == inner_len {
            self.last.as_mut()
        } else {
            None
        }
    }

    /// Appends a syntax tree node onto the end of this punctuated sequence. The
    /// sequence must already have a trailing punctuation, or be empty.
    ///
    /// Use [`push`] instead if the punctuated sequence may or may not already
    /// have trailing punctuation.
    ///
    /// [`push`]: Punctuated::push
    ///
    /// # Panics
    ///
    /// Panics if the sequence is nonempty and does not already have a trailing
    /// punctuation.
    pub fn push_value(&mut self, value: T) {
        if !self.empty_or_trailing() {
            panic!(
                "Punctuated::push_value: cannot push value if Punctuated is missing trailing punctuation"
            );
        };
        assert!(
            self.empty_or_trailing(),
            "Punctuated::push_value: cannot push value if Punctuated is missing trailing punctuation",
        );

        self.last = Some(value);
    }

    /// Appends a trailing punctuation onto the end of this punctuated sequence.
    /// The sequence must be non-empty and must not already have trailing
    /// punctuation.
    ///
    /// # Panics
    ///
    /// Panics if the sequence is empty or already has a trailing punctuation.
    pub fn push_punct(&mut self, punctuation: Sep) {
        if !self.last.is_some() {
            panic!(
                "Punctuated::push_punct: cannot push punctuation if Punctuated is empty or already has trailing punctuation"
            )
        };
        assert!(
            self.last.is_some(),
            "Punctuated::push_punct: cannot push punctuation if Punctuated is empty or already has trailing punctuation",
        );

        let last = self.last.take().unwrap();
        self.inner.push((last, punctuation));
    }

    /// Removes the trailing punctuation from this punctuated sequence, or
    /// `None` if there isn't any.
    pub fn pop_punct(&mut self) -> Option<Sep> {
        if self.last.is_some() {
            None
        } else {
            let (t, p) = self.inner.pop()?;
            self.last = Some(t);
            Some(p)
        }
    }

    /// Determines whether this punctuated sequence ends with a trailing
    /// punctuation.
    pub fn trailing_punct(&self) -> bool {
        self.last.is_none() && !self.is_empty()
    }

    /// Returns true if either this `Punctuated` is empty, or it has a trailing
    /// punctuation.
    ///
    /// Equivalent to `punctuated.is_empty() || punctuated.trailing_punct()`.
    pub fn empty_or_trailing(&self) -> bool {
        self.last.is_none()
    }

    /// Convert this into a `Vec` of items.
    pub fn into_items(self) -> Vec<T> {
        let mut out = self.inner.into_iter().map(|v| v.0).collect::<Vec<_>>();
        if let Some(last) = self.last {
            out.push(last);
        }

        out
    }
    /// Convert this into a `Vec` of seperators.
    pub fn into_seps(self) -> Vec<Sep> {
        self.inner.into_iter().map(|v| v.1).collect::<Vec<_>>()
    }
    /// Parse until the provided terminator. The terminator is NOT consumed.
    ///
    /// The provided `terminator` function/closure should return `true` when it
    /// should terminate.
    pub fn parse_punctuated(
        stream: &mut TokenStream<'_>,
        file: FileRef,
        mut terminator: impl FnMut(TokenRaw) -> bool,
    ) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        let mut diags = Vec::new();
        let mut items = Vec::new();
        let mut last = None;

        loop {
            if stream.peek().map(|v| terminator(v.value)).unwrap_or(false) {
                break;
            }

            if let Some(last) = last.take() {
                let sep = try_or_append!(diags, Sep::parse(stream, file));

                let sep = if let Some(sep) = sep {
                    sep
                } else {
                    diags.push(Diagnostic {
                        level: Level::FatalNow,
                        issue: "failed to parse separator of punctuated list".to_string(),
                        help: None,
                        loc: None,
                        source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                    });
                    return FatalErr(diags);
                };

                items.push((last, sep));
            } else {
                let val = try_or_append!(diags, T::parse(stream, file));

                last = if let Some(val) = val {
                    Some(val)
                } else {
                    diags.push(Diagnostic {
                        level: Level::FatalNow,
                        issue: "failed to parse item of punctuated list".to_string(),
                        help: None,
                        loc: None,
                        source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                    });
                    return FatalErr(diags);
                };
            }
        }

        Ok(Punctuated { inner: items, last }, diags)
    }
}

/// A version of [`Punctuated`] with the opening and closing token specified.
pub struct EnclosedPunctuated<T: Parse, Sep: Parse, Open: Parse, Close: TokenItem> {
    /// The opening item.
    pub open: Open,
    /// The contents.
    pub punct: Punctuated<T, Sep>,
    /// The closing item.
    pub close: Close,
    /// The smallest span enclosing all of the items.
    pub span: Span,
}

/// Type alias for [`EnclosedPunctuated`] with open and closing () parens.
pub type ParenPunctuated<T, Sep> = EnclosedPunctuated<T, Sep, OpenParen, CloseParen>;
/// Type alias for [`EnclosedPunctuated`] with open and closing [] brackets.
pub type BracketPunctuated<T, Sep> = EnclosedPunctuated<T, Sep, OpenBracket, CloseBracket>;
/// Type alias for [`EnclosedPunctuated`] with open and closing {} braces.
pub type BracePunctuated<T, Sep> = EnclosedPunctuated<T, Sep, OpenBrace, CloseBrace>;

impl<T: Parse, Sep: Parse, Open: Parse, Close: TokenItem> Parse
    for EnclosedPunctuated<T, Sep, Open, Close>
{
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        let mut diags = Vec::new();

        let start = stream.current_byte_loc_res()?.0.unwrap();

        let open = try_or_append!(diags, Open::parse(stream, file));
        let punct = try_or_append!(
            diags,
            Punctuated::<T, Sep>::parse_punctuated(stream, file, |v| v == Close::TOKEN)
        );
        let close = try_or_append!(diags, Close::parse(stream, file));

        let end = stream.current_byte_loc();
        let span = Span::new(file, start, end);

        if let Some(open) = open
            && let Some(punct) = punct
            && let Some(close) = close
        {
            Ok(
                Self {
                    punct,
                    open,
                    close,
                    span,
                },
                diags,
            )
        } else {
            diags.push(Diagnostic {
                level: Level::FatalNow,
                issue: "failed to parse enclosed punctuated list".to_string(),
                help: None,
                loc: Some(span),
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            });
            FatalErr(diags)
        }
    }
}

/// A pin definition file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinsFile {
    /// The bindings.
    pub bindings: Vec<PinBinding>,
    /// The span enclosing the entire file.
    pub span: Span,
}

impl Parse for PinsFile {
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        let start = stream.current_byte_loc_res()?.0.unwrap();

        let mut out = Vec::new();
        let mut diags = Vec::new();

        while stream.has_more() {
            let val = try_or_append!(diags, PinBinding::parse(stream, file));
            if let Some(binding) = val {
                out.push(binding);
            }
        }

        let end = out.last().and_then(|v| v.span.end_byte());

        Ok(
            PinsFile {
                bindings: out,
                span: Span::new(file, start, end),
            },
            diags,
        )
    }
}

/// A single pin binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinBinding {
    /// The pin the target is mapped to.
    pub logical: LogicalPin,
    /// The equal token separator.
    pub eq: TokenT![=],
    /// The pin to map from.
    pub target: TargetPin,
    /// The semicolon at the end.
    pub semicolon: TokenT![;],
    /// The smallest span enclosing the entire binding.
    pub span: Span,
}

impl Parse for PinBinding {
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        let start = stream.current_byte_loc_res()?.0.unwrap();

        let mut diags = Vec::new();

        let logical = try_or_append!(diags, LogicalPin::parse(stream, file));
        let eq = try_or_append!(diags, <TokenT![=]>::parse(stream, file));
        let target = try_or_append!(diags, TargetPin::parse(stream, file));
        let semicolon = try_or_append!(diags, <TokenT![;]>::parse(stream, file));

        let end = stream.current_byte_loc_res()?.0.unwrap();

        if let Some(logical) = logical
            && let Some(eq) = eq
            && let Some(target) = target
            && let Some(semicolon) = semicolon
        {
            Ok(
                Self {
                    logical,
                    eq,
                    target,
                    semicolon,
                    span: Span::new(file, start, Some(end)),
                },
                diags,
            )
        } else {
            RecoverableErr(diags)
        }
    }
}

/// The logical pin something is mapped to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogicalPin {
    /// A pin number.
    Number(u32, Span),
    /// An explicit pin number, ignoring mappings.
    Explicit(u32, Span),
    /// A pin name.
    Name(Ident),
}

impl Parse for LogicalPin {
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        let tok = expect_some!(peek stream @ file);
        let peeked = tok.value;
        let mut diags = Vec::new();
        match match peeked {
            TokenRaw::Ident(_) => try_or_append!(diags, Ident::parse(stream, file)).map(Self::Name),
            TokenRaw::NumLit(_) => {
                let val = try_or_append!(diags, <(u32, Span)>::parse(stream, file));
                val.map(|v: (u32, Span)| Self::Number(v.0, v.1))
            }
            TokenRaw::Pound if !stream.is_pin_file() => {
                stream.next();
                let val = try_or_append!(diags, <(u32, Span)>::parse(stream, file));
                val.map(|v: (u32, Span)| Self::Explicit(v.0, v.1))
            }
            _ => {
                if peeked == TokenRaw::Pound {
                    stream.next();
                    stream.next();
                }

                diags = vec![Diagnostic {
                    level: if matches!(peeked, TokenRaw::StrLit(_) | TokenRaw::Pound) {
                        Level::Error
                    } else {
                        Level::FatalNow
                    },
                    issue: "expected a logical pin".to_string(),
                    help: if let TokenRaw::StrLit(lit) = peeked
                        && !stream.ctx.get_string(lit).contains(char::is_whitespace)
                    {
                        Some(vec![(
                            format!(
                                "logical pins are idents or number literals, not strings: `{}`",
                                stream.ctx.get_string(lit)
                            ),
                            None,
                        )])
                    } else if peeked == TokenRaw::Pound {
                        Some(vec![(
                            "in pin definitions, no # is put before pin numbers".to_string(),
                            Some(Span::new(
                                file,
                                tok.span.start_byte(),
                                Some(tok.span.start_byte() + 1),
                            )),
                        )])
                    } else {
                        None
                    },
                    loc: Some(tok.span),
                    source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                }];

                return if matches!(peeked, TokenRaw::StrLit(_) | TokenRaw::Pound) {
                    RecoverableErr(diags)
                } else {
                    FatalErr(diags)
                };
            }
        } {
            Some(v) => Ok(v, diags),
            None => RecoverableErr(diags),
        }
    }
}

/// The target pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetPin(pub u32, pub Span);

impl Parse for TargetPin {
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        if stream.peek().map(|v| v.value) == Some(TokenRaw::Pound) {
            let span = stream.next().unwrap().span;

            stream.next();

            return RecoverableErr(vec![Diagnostic {
                level: Level::Error,
                issue: "expected a target pin".to_string(),
                help: Some(vec![(
                    "in pin definitions, no # is put before pin numbers".to_string(),
                    None,
                )]),
                loc: Some(span),
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            }]);
        }
        let (val, diags) = <(u32, Span)>::parse(stream, file)?;
        if let Some(val) = val {
            Ok(TargetPin(val.0, val.1), diags)
        } else {
            FatalErr(diags)
        }
    }
}

impl Parse for (u32, Span) {
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        let tok = needs!(expect_tok!(consume stream @ file => TokenRaw::NumLit(_)));

        let lit = unwrap_tok_inner!(tok => TokenRaw::NumLit);
        let lit = stream.ctx.get_num_lit(lit);

        let val: u32 = match u32::from_str_radix(&lit.contents, lit.base as u32) {
            Result::Ok(v) => v,
            Err(err) => {
                return FatalErr(vec![Diagnostic {
                    level: Level::FatalNow,
                    issue: format!("failed parsing number literal: {err}"),
                    help: None,
                    loc: Some(tok.span),
                    source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                }]);
            }
        };

        Ok((val, tok.span), vec![])
    }
}

/// A path to an item.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Path(pub Punctuated<Ident, TokenT![::]>);

impl Parse for Path {
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        Punctuated::parse_punctuated(stream, file, |v| {
            !matches!(v, TokenRaw::Ident(_) | TokenRaw::PathSep)
        })
        .map(Self)
    }
}

/// A visibility (nothing or `pub`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vis {
    /// The item this is applied to is public.
    Public(Span),
    /// The item doesn't have a modifier and thus is private.
    Private,
}

impl Vis {
    /// Parse a visibility. If the next item in the stream is not
    /// [`TokenRaw::KwPub`], doesn't consume anything.
    pub fn parse_optional(stream: &mut TokenStream<'_>) -> Self {
        if matches!(stream.peek().map(|t| t.value), Some(TokenRaw::KwPub)) {
            let tok = stream.next().unwrap();
            Vis::Public(tok.span)
        } else {
            Vis::Private
        }
    }
}

/// The direction of a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortDir {
    /// Signal comes in.
    In(KwIn),
    /// Signal goes out.
    Out(KwOut),
}

impl Parse for PortDir {
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        let tok = stream.peek().unwrap();

        match tok.value {
            TokenRaw::KwIn => Ok(PortDir::In(KwIn::parse(stream, file).unwrap().0), vec![]),
            TokenRaw::KwOut => Ok(PortDir::Out(KwOut::parse(stream, file).unwrap().0), vec![]),
            _ => FatalErr(vec![Diagnostic {
                level: Level::FatalNow,
                issue: format!("expected `in` or `out`, got \"{:?}\"", tok.value),
                help: None,
                loc: Some(Span::new(
                    file,
                    stream.current_byte_loc_res()?.0.unwrap(),
                    stream.next_byte_loc(),
                )),
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            }]),
        }
    }
}

/// The type of a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortKind {
    /// A one-bit wire.
    Wire(KwWire),
    /// A signal mapped to a clock.
    ClockWire(KwClock, KwWire),
    /// A register.
    Reg(KwReg),
    /// A one-bit wire connected to a register.
    RegWire(KwReg, KwWire),
}

impl Parse for PortKind {
    fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
        no_eof!(stream @ file);

        let tok = stream.peek().unwrap();

        match tok.value {
            TokenRaw::KwWire => Ok(
                PortKind::Wire(KwWire::parse(stream, file).unwrap().0),
                vec![],
            ),
            TokenRaw::KwClock => {
                let clock = KwClock::parse(stream, file).unwrap().0;
                let tok2 = stream.peek();

                match tok2.map(|v| v.value) {
                    Some(TokenRaw::KwWire) => Ok(
                        PortKind::ClockWire(clock, KwWire::parse(stream, file).unwrap().0),
                        vec![],
                    ),
                    _ => {
                        let mut help = vec![(
                            "insert `wire` here".to_string(),
                            Some(Span::new(
                                file,
                                tok.span.end_byte().unwrap(),
                                Some(
                                    tok2.map(|v| v.span.start_byte())
                                        .unwrap_or(tok.span.end_byte().unwrap()),
                                ),
                            )),
                        )];

                        if let Some(tok2) = tok2 {
                            help.push(("replace this with `wire`".to_string(), Some(tok2.span)));
                        }

                        RecoverableErr(vec![Diagnostic {
                            level: Level::FatalNow,
                            issue: "expected `clock wire`, got just `clock`".to_string(),
                            help: Some(help),
                            loc: Some(tok.span),
                            source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                        }])
                    }
                }
            }
            TokenRaw::KwReg => {
                let tok2 = stream.peek().unwrap();

                Ok(
                    match tok2.value {
                        TokenRaw::KwWire => PortKind::RegWire(
                            KwReg::parse(stream, file).unwrap().0,
                            KwWire::parse(stream, file).unwrap().0,
                        ),
                        _ => PortKind::Reg(KwReg::parse(stream, file).unwrap().0),
                    },
                    vec![],
                )
            }
            _ => FatalErr(vec![Diagnostic {
                level: Level::FatalNow,
                issue: format!(
                    "expected `wire`, `clock wire`, `reg`, or `reg wire`, got \"{:?}\"",
                    tok.value
                ),
                help: None,
                loc: Some(Span::new(
                    file,
                    stream.current_byte_loc_res()?.0.unwrap(),
                    stream.next_byte_loc(),
                )),
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            }]),
        }
    }
}

/// A binary operator.
#[expect(missing_docs, reason = "operators are self-explanatory")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BinOp {
    And(And, Option<And>),
    Or(Or, Option<Or>),
    Xor(Caret),
    Add(Plus),
    Sub(Minus),
    Div(Slash),
    Mul(Star),
    Gt(Gt),
    Lt(Lt),
    Neq(Not, Eq),
    Eq(EqEq),
    GtEq(Gt, Eq),
    LtEq(Lt, Eq),
}

/// A unary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    /// Bitwise not
    Not(Not),
    /// Two's compliment negation
    Negate(Minus),
    /// Symmetry with -a (+a).
    Plus(Plus),
}
