//! RustyRTL language
#![feature(try_trait_v2)]
#![feature(test)]

pub mod ctx;
pub mod diags;
pub mod parsing;
pub mod span;
pub mod types;

#[cfg(test)]
mod test;
