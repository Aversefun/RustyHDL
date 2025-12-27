//! GLaDOS
extern crate test;

use std::hint::black_box;

use crate::{
    ctx::Ctx,
    parsing::{
        self,
        parse::{Parse, PinsFile},
        tokens::{Token, TokenRaw, TokenStream, tokenize},
    },
    span::Span,
};

#[test]
fn port_kind_errors() {
    let mut ctx = Ctx::new();
    let file = ctx.add_file("-".into(), "clock".into());

    let mut stream = TokenStream::new(
        [Token {
            value: TokenRaw::KwClock,
            span: Span::new(file, 0, Some(6)),
        }]
        .into_iter(),
        &mut ctx,
        false,
    );

    let _ = parsing::parse::PortKind::parse(&mut stream, file);
}

#[bench]
fn bench_tokenizer1(bencher: &mut test::Bencher) {
    const INPUT1: &str = include_str!("../example.rr");

    let mut ctx = Ctx::new();
    let file1 = ctx.add_file("example.rr".into(), INPUT1.into());

    bencher.iter(|| {
        for v in black_box(tokenize(
            black_box(&mut INPUT1.as_bytes()),
            &mut ctx,
            file1,
            false,
        )) {
            let _ = black_box(v);
        }
    });
}

#[bench]
fn bench_tokenizer2(bencher: &mut test::Bencher) {
    const INPUT2: &str = include_str!("../example.pins");

    let mut ctx = Ctx::new();
    let file2 = ctx.add_file("example.pins".into(), INPUT2.into());

    bencher.iter(|| {
        for v in black_box(tokenize(
            black_box(&mut INPUT2.as_bytes()),
            &mut ctx,
            file2,
            true,
        )) {
            let _ = black_box(v);
        }
    });
}

#[bench]
fn bench_parser2(bencher: &mut test::Bencher) {
    const INPUT2: &'static str = include_str!("../example.pins");

    let mut ctx = Ctx::new();
    let file2 = ctx.add_file("example.pins".into(), INPUT2.into());

    let tokens = tokenize(&mut INPUT2.as_bytes(), &mut ctx, file2, true)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    bencher.iter(|| {
        let tokens = tokens.clone();
        let mut stream = TokenStream::new(tokens.into_iter(), &mut ctx, true);
        
        black_box(PinsFile::parse(black_box(&mut stream), file2)).unwrap();
    });
}
