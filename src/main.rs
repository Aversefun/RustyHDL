//! Entrypoint to rrtlc.

use std::{error::Error, fs::OpenOptions, io::Read};

use rustyhdl::{
    ctx::Ctx,
    parsing::{
        parse::{Parse, PinsFile},
        tokens::{self, TokenStream},
    },
};

fn main() -> Result<(), Box<dyn Error>> {
    let file_name = "example.pins";
    let is_pin_file = true;

    let mut ctx = Ctx::new();

    let mut contents = String::new();
    OpenOptions::new()
        .read(true)
        .open(file_name)?
        .read_to_string(&mut contents)?;

    let file = ctx.add_file(file_name.into(), contents);

    let tokens = tokens::tokenize(
        &mut OpenOptions::new().read(true).open(file_name)?,
        &mut ctx,
        file,
        is_pin_file,
    )
    .collect::<Vec<_>>();

    let mut out_tokens = Vec::new();
    let mut exit_after = false;
    for tok in tokens {
        match tok {
            Ok(tok) => {
                out_tokens.push(tok);
            }
            Err(err) => {
                eprintln!("{}", err.clone().format(&ctx));
                if err.level.aborts_immediately() {
                    std::process::exit(1);
                } else if err.level.is_fatal() {
                    exit_after = true;
                }
            }
        }
    }

    if exit_after {
        std::process::exit(1);
    }

    std::fs::write(format!("{file_name}.tokens"), format!("{:#?}", out_tokens))?;

    let mut stream = TokenStream::new(out_tokens.into_iter(), &mut ctx, is_pin_file);

    let res = PinsFile::parse(&mut stream, file);

    for err in res.diags() {
        eprintln!("{}", err.clone().format(stream.ctx));
    }

    if res.is_fatal() {
        std::process::exit(1);
    }

    let res = res.unwrap();

    eprintln!("{:#?}", res);

    Ok(())
}
