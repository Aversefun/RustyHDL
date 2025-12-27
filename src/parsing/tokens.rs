//! Tokenization.

use std::{io::Read, iter::Peekable};

use crate::{
    ctx::{Ctx, FileRef, IdentRef, NumLitRef, StrLitRef},
    diags::{Diagnostic, Level},
    parsing::parse::{ParsingResult, expect_some, expect_tok, needs, no_eof, unwrap_tok_inner},
    span::Span,
    types::NumberLit,
};

macro_rules! spanned {
    {$( $(#[$meta:meta])* $vis:vis $name:ident $([$branch:tt])?),* $(,)?} => {
        $(
            $(#[$meta])*
            ///
            /// Don't try to remember the name of this struct - use [TokenT!]
            /// instead.
            #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
            $vis struct $name {
                /// The span fully containing this item.
                pub span: crate::span::Span,
            }

            impl $crate::parsing::parse::TokenItemSealed for $name {}

            impl $crate::parsing::parse::TokenItem for $name {
                const TOKEN: TokenRaw = TokenRaw::$name;
            }

            impl $crate::parsing::parse::Parse for $name {
                fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
                    no_eof!(stream @ file);
                    let start = stream.current_byte_loc_res()?.0.unwrap();
                    expect_tok!(consume stream @ file => TokenRaw::$name)?;
                    let end = stream.current_byte_loc_res()?.0.unwrap();
                    ParsingResult::Ok(Self {
                        span: Span::new(file, start, Some(end))
                    }, vec![])
                }
            }
        )*
        /// Returns the type associated with a specific value.
        #[macro_export]
        macro_rules! TokenT {
            $(
                $([$branch] => { $crate::parsing::tokens::$name };)?
            )*
        }

        pub use TokenT;
    };
    {$($(#[$meta:meta])* $vis:vis $name:ident ($inner:ty)),* $(,)?} => {
        $(
            $(#[$meta])*
            #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
            $vis struct $name {
                /// The span fully containing this item.
                pub span: crate::span::Span,
                /// The contained value.
                pub inner: $inner,
            }

            impl $crate::parsing::parse::Parse for $name {
                fn parse(stream: &mut TokenStream<'_>, file: FileRef) -> ParsingResult<Self> {
                    no_eof!(stream @ file);
                    let start = stream.current_byte_loc().unwrap();
                    let tok = needs!(expect_tok!(consume stream @ file => TokenRaw::$name(_)));

                    let inner = unwrap_tok_inner!(tok => TokenRaw::$name);
                    let end = stream.current_byte_loc().unwrap();
                    ParsingResult::Ok(Self {
                        span: Span::new(file, start, Some(end)),
                        inner
                    }, vec![])
                }
            }
        )*
    };
}

spanned! {
    /// `mod`
    pub KwMod [mod],

    /// {
    pub OpenBrace,

    /// }
    pub CloseBrace,

    /// `pub`
    pub KwPub [pub],

    /// `comb`
    pub KwComb [comb],

    /// (
    pub OpenParen,

    /// )
    pub CloseParen,

    /// :
    pub Colon [:],

    /// ->
    pub ThinArrow [->],

    /// +
    pub Plus [+],

    /// -
    pub Minus [-],

    /// /
    pub Slash [/],

    /// *
    pub Star [*],

    /// ==
    pub EqEq [==],

    /// `enum`
    pub KwEnum [enum],

    /// ,
    pub Comma [,],

    /// `component`
    pub KwComponent [component],

    /// `in`
    pub KwIn [in],

    /// `out`
    pub KwOut [out],

    /// ;
    pub Semicolon [;],

    /// `reg`
    pub KwReg [reg],

    /// `wire`
    pub KwWire [wire],

    /// ::
    pub PathSep [::],

    /// =
    pub Eq [=],

    /// `reset`
    pub KwReset [reset],

    /// .
    pub Dot [.],

    /// #
    pub Pound [#],

    /// [
    pub OpenBracket,

    /// ]
    pub CloseBracket,

    /// `on`
    pub KwOn [on],

    /// `rising`
    pub KwRising [rising],

    /// `falling`
    pub KwFalling [falling],

    /// `seq`
    pub KwSeq [seq],

    /// `match`
    pub KwMatch [match],

    /// =>
    pub FatArrow [=>],

    /// `if`
    pub KwIf [if],

    /// `let`
    pub KwLet [let],

    /// `inst`
    pub KwInst [inst],

    /// @
    pub At [@],

    /// `latched`
    pub KwLatched [latched],

    /// `clock`
    pub KwClock [clock],

    /// &
    pub And [&],

    /// |
    pub Or [|],

    /// ^
    pub Caret [^],

    /// !
    pub Not [!],

    /// >
    pub Lt [>],

    /// <
    pub Gt [<],

    /// `true`
    pub KwTrue [true],

    /// `false`
    pub KwFalse [false],

    /// `logic`
    pub KwLogic [logic],

    /// `as`
    pub KwAs [as],

    /// `return`
    pub KwReturn [return],
}

spanned! {
    /// An identifier in the source code.
    pub Ident (IdentRef),
    /// A string literal in the source code.
    pub StrLit (StrLitRef),
    /// A numeric literal in the source code.
    pub NumLit (NumLitRef),
}

/// The raw value of a token without span information.
#[expect(missing_docs, reason = "self-explanatory")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenRaw {
    /// mod
    KwMod,
    Ident(IdentRef),
    StrLit(StrLitRef),
    /// {
    OpenBrace,
    /// }
    CloseBrace,
    KwPub,
    KwComb,
    /// (
    OpenParen,
    /// )
    CloseParen,
    /// :
    Colon,
    /// ->
    ThinArrow,
    /// +
    Plus,
    /// -
    Minus,
    /// /
    Slash,
    /// *
    Star,
    NumLit(NumLitRef),
    /// ==
    EqEq,
    KwEnum,
    /// ,
    Comma,
    KwComponent,
    KwIn,
    KwOut,
    /// ;
    Semicolon,
    KwReg,
    KwWire,
    /// ::
    PathSep,
    /// =
    Eq,
    KwReset,
    /// .
    Dot,
    /// #
    Pound,
    /// [
    OpenBracket,
    /// ]
    CloseBracket,
    KwOn,
    KwRising,
    KwFalling,
    KwSeq,
    KwMatch,
    /// =>
    FatArrow,
    KwIf,
    KwLet,
    KwInst,
    /// @
    At,
    KwLatched,
    KwClock,
    /// &
    And,
    /// |
    Or,
    /// ^
    Caret,
    /// !
    Not,
    /// >
    Lt,
    /// <
    Gt,
    KwTrue,
    KwFalse,
    KwLogic,
    KwAs,
    KwReturn,
}

/// A token output by the tokenizer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    /// The actual, raw, value of the token.
    pub value: TokenRaw,
    /// The span enclosing the token.
    pub span: Span,
}

struct TokenStreamImpl<'a> {
    input: Peekable<Box<dyn Iterator<Item = Result<char, std::io::Error>> + 'a>>,
    ctx: &'a mut Ctx,
    loc: u32,
    file: FileRef,
    is_pin_def: bool,
}

impl Iterator for TokenStreamImpl<'_> {
    type Item = Result<Token, Diagnostic>;
    fn next(&mut self) -> Option<Self::Item> {
        Some(match self.input.next()? {
            Ok(v) => {
                let token_start = self.loc;
                self.loc += v.len_utf8() as u32;

                let out = Ok(Token {
                    value: match v {
                        '{' if !self.is_pin_def => TokenRaw::OpenBrace,
                        '}' if !self.is_pin_def => TokenRaw::CloseBrace,
                        '[' if !self.is_pin_def => TokenRaw::OpenBracket,
                        ']' if !self.is_pin_def => TokenRaw::CloseBracket,
                        '(' if !self.is_pin_def => TokenRaw::OpenParen,
                        ')' if !self.is_pin_def => TokenRaw::CloseParen,
                        '.' if !self.is_pin_def => TokenRaw::Dot,
                        '@' => TokenRaw::At,
                        ':' if !self.is_pin_def => {
                            if matches!(self.input.peek(), Some(Ok(':'))) {
                                self.input.next();
                                self.loc += 1;
                                TokenRaw::PathSep
                            } else {
                                TokenRaw::Colon
                            }
                        }

                        '#' => TokenRaw::Pound,
                        '+' if !self.is_pin_def => TokenRaw::Plus,
                        '-' if !self.is_pin_def => {
                            if matches!(self.input.peek(), Some(Ok('>'))) {
                                self.input.next();
                                self.loc += 1;
                                TokenRaw::ThinArrow
                            } else {
                                TokenRaw::Minus
                            }
                        }

                        '/' => {
                            if matches!(self.input.peek(), Some(Ok('/'))) {
                                self.input.next();
                                self.loc += 1;

                                while let Some(Ok(c)) = self.input.peek() {
                                    let c = *c;
                                    if c == '\n' {
                                        break;
                                    }
                                    self.input.next();
                                    self.loc += c.len_utf8() as u32;
                                }

                                return self.next();
                            } else if !self.is_pin_def {
                                TokenRaw::Slash
                            } else {
                                return Some(Err(Diagnostic {
                                    level: crate::diags::Level::Error,
                                    issue: format!(
                                        "unrecognized character: '{}'",
                                        v.escape_debug()
                                    ),
                                    help: None,
                                    loc: Some(Span::new(self.file, self.loc, Some(self.loc + 1))),
                                    source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                                }));
                            }
                        }

                        '*' if !self.is_pin_def => TokenRaw::Star,
                        '=' => match self.input.peek() {
                            Some(Ok('>')) if !self.is_pin_def => {
                                self.input.next();
                                self.loc += 1;
                                TokenRaw::FatArrow
                            }
                            Some(Ok('=')) if !self.is_pin_def => {
                                self.input.next();
                                self.loc += 1;
                                TokenRaw::EqEq
                            }
                            _ => TokenRaw::Eq,
                        },

                        '^' if !self.is_pin_def => TokenRaw::Caret,
                        '&' if !self.is_pin_def => TokenRaw::And,

                        '|' if !self.is_pin_def => TokenRaw::Or,

                        '!' if !self.is_pin_def => TokenRaw::Not,
                        '<' if !self.is_pin_def => TokenRaw::Lt,
                        '>' if !self.is_pin_def => TokenRaw::Gt,
                        ';' => TokenRaw::Semicolon,
                        ',' if !self.is_pin_def => TokenRaw::Comma,
                        v @ ('a'..='z' | 'A'..='Z') => {
                            // idents
                            let mut contents = String::from(v);

                            while let Some(Ok(c)) = self.input.peek() {
                                if c.is_alphanumeric() || *c == '_' {
                                    contents.push(*c);
                                    self.input.next();
                                } else {
                                    break;
                                }
                            }

                            self.loc += (contents.as_bytes().len() - 1) as u32;

                            let out = match contents.as_str() {
                                "mod" => TokenRaw::KwMod,
                                "pub" => TokenRaw::KwPub,
                                "comb" => TokenRaw::KwComb,
                                "enum" => TokenRaw::KwEnum,
                                "component" => TokenRaw::KwComponent,
                                "in" => TokenRaw::KwIn,
                                "out" => TokenRaw::KwOut,
                                "reg" => TokenRaw::KwReg,
                                "wire" => TokenRaw::KwWire,
                                "reset" => TokenRaw::KwReset,
                                "on" => TokenRaw::KwOn,
                                "rising" => TokenRaw::KwRising,
                                "falling" => TokenRaw::KwFalling,
                                "seq" => TokenRaw::KwSeq,
                                "match" => TokenRaw::KwMatch,
                                "latched" => TokenRaw::KwLatched,
                                "clock" => TokenRaw::KwClock,
                                "if" => TokenRaw::KwIf,
                                "true" => TokenRaw::KwTrue,
                                "false" => TokenRaw::KwFalse,
                                "logic" => TokenRaw::KwLogic,
                                "as" => TokenRaw::KwAs,
                                _ => {
                                    let refr = self.ctx.add_ident(contents);
                                    TokenRaw::Ident(refr)
                                }
                            };
                            if !matches!(out, TokenRaw::Ident(_)) && self.is_pin_def {
                                return Some(Err(Diagnostic {
                                    level: crate::diags::Level::Error,
                                    issue: "keywords not allowed in pin definition files"
                                        .to_string(),
                                    help: None,
                                    loc: Some(Span::new(self.file, self.loc, Some(self.loc + 1))),
                                    source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                                }));
                            }
                            out
                        }
                        c if c.is_ascii_digit() => {
                            let mut contents = String::new();

                            let base = if c == '0' {
                                match self.input.peek() {
                                    Some(Ok('x')) => {
                                        self.input.next();
                                        self.loc += 1;
                                        16
                                    }
                                    Some(Ok('b')) => {
                                        self.input.next();
                                        self.loc += 1;
                                        2
                                    }
                                    _ => {
                                        contents.push('0');
                                        10
                                    }
                                }
                            } else {
                                contents.push(c);
                                10
                            };

                            while let Some(Ok(c)) = self.input.peek() {
                                if c.is_ascii_digit() || *c == '_' {
                                    if *c != '_' {
                                        contents.push(*c);
                                    }
                                    self.input.next();
                                    self.loc += 1;
                                } else {
                                    break;
                                }
                            }

                            let refr = self.ctx.add_num_lit(NumberLit { contents, base });
                            TokenRaw::NumLit(refr)
                        }

                        c if c.is_whitespace() => {
                            self.loc += (c.len_utf8() - 1) as u32;
                            return self.next();
                        }

                        '"' if !self.is_pin_def => {
                            let mut out = String::new();

                            let mut proper_ending = false;

                            while let Some(Ok(c)) = self.input.peek() {
                                let c = *c;
                                if c == '"' {
                                    self.input.next();
                                    self.loc += 1;
                                    proper_ending = true;
                                    break;
                                }

                                self.input.next();
                                self.loc += c.len_utf8() as u32;
                                out.push(c);
                            }

                            if !proper_ending {
                                return Some(Err(Diagnostic {
                                    level: crate::diags::Level::FatalNow,
                                    issue: "unterminated string literal".to_string(),
                                    help: None,
                                    loc: Some(Span::new(self.file, self.loc, None)),
                                    source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                                }));
                            }

                            let refr = self.ctx.add_string(out);

                            TokenRaw::StrLit(refr)
                        }

                        _ => {
                            return Some(Err(Diagnostic {
                                level: crate::diags::Level::Error,
                                issue: format!("unrecognized character: '{}'", v.escape_debug()),
                                help: None,
                                loc: Some(Span::new(self.file, self.loc, Some(self.loc + 1))),
                                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
                            }));
                        }
                    },
                    span: Span::new(self.file, token_start, Some(self.loc)),
                });
                debug_assert!(self.input.peek().is_some() || self.input.next().is_none());
                out
            }
            Err(err) => Err(Diagnostic {
                level: crate::diags::Level::FatalNow,
                issue: format!("io error: {err}"),
                help: None,
                loc: Some(Span::new(self.file, self.loc, Some(self.loc + 1))),
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            }),
        })
    }
}

use std::io::{self, BufRead, BufReader};

fn chars_from_read<R: Read>(reader: R) -> impl Iterator<Item = io::Result<char>> {
    let mut buf = BufReader::new(reader);
    let mut pending = String::new();

    std::iter::from_fn(move || {
        loop {
            if let Some(ch) = pending.pop() {
                return Some(Ok(ch));
            }

            let mut bytes = Vec::new();
            match buf.read_until(b'\n', &mut bytes) {
                Ok(0) => return None,
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };

            match std::str::from_utf8(&bytes) {
                Ok(s) => pending = s.chars().rev().collect(),
                Err(_) => {
                    return Some(Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "invalid UTF-8",
                    )));
                }
            }
        }
    })
}

/// Tokenize a stream of input data.
pub fn tokenize<'a>(
    input: &'a mut (dyn Read + 'static),
    ctx: &'a mut Ctx,
    file: FileRef,
    is_pin_def: bool,
) -> impl Iterator<Item = Result<Token, Diagnostic>> {
    TokenStreamImpl {
        input: (Box::new(chars_from_read(input))
            as Box<dyn Iterator<Item = Result<char, std::io::Error>>>)
            .peekable(),
        ctx,
        loc: 0,
        file,
        is_pin_def,
    }
}

/// A stream of tokens. Stores the current location in bytes which can be used
/// to create a [`Span`].
pub struct TokenStream<'a> {
    peekable: Peekable<Box<dyn Iterator<Item = Token> + 'a>>,
    loc: u32,
    ended: bool,
    /// The associated [`Ctx`] with this stream..
    pub ctx: &'a mut Ctx,
    is_pin_file: bool,
}

impl<'a> TokenStream<'a> {
    /// Create a new `TokenStream`.
    pub fn new(
        iter: impl Iterator<Item = Token> + 'a,
        ctx: &'a mut Ctx,
        is_pin_file: bool,
    ) -> Self {
        Self {
            peekable: (Box::new(iter) as Box<dyn Iterator<Item = Token> + 'a>).peekable(),
            loc: 0,
            ended: false,
            ctx,
            is_pin_file,
        }
    }
    /// Whether there are more tokens in the stream.
    pub fn has_more(&mut self) -> bool {
        self.peek().is_some()
    }
    /// Whether this file is a pin file.
    pub fn is_pin_file(&self) -> bool {
        self.is_pin_file
    }
    /// Peek at the next value without consuming it.
    pub fn peek(&mut self) -> Option<Token> {
        self.peekable.peek().copied()
    }
    /// Returns the current byte location.
    pub fn current_byte_loc(&self) -> Option<u32> {
        if self.ended { None } else { Some(self.loc) }
    }
    /// The last byte loc. At the start of the stream will be 0 and at the end
    /// will be the length of the stream in bytes (minus one).
    pub fn last_byte_loc(&self) -> u32 {
        self.loc
    }
    /// The current byte loc, wrapped in a ParsingResult for try operator `?`
    /// usage.
    pub fn current_byte_loc_res(&self) -> ParsingResult<u32> {
        match self.current_byte_loc() {
            Some(v) => ParsingResult::Ok(v, vec![]),
            None => ParsingResult::FatalErr(vec![Diagnostic {
                level: Level::CompilerBug,
                issue: "attempted to parse past the end of the stream".to_string(),
                help: None,
                loc: None,
                source: Some(format!("{}:{}:{}", file!(), line!(), column!())),
            }]),
        }
    }
    /// Returns the next byte location.
    pub fn next_byte_loc(&mut self) -> Option<u32> {
        self.peek().and_then(|v| v.span.end_byte())
    }
}

impl Iterator for TokenStream<'_> {
    type Item = Token;
    fn next(&mut self) -> Option<Self::Item> {
        let val = self.peekable.next();
        if let Some(val) = val {
            self.loc = val.span.end_byte().unwrap();
        } else {
            self.ended = true;
        }
        val
    }
}
