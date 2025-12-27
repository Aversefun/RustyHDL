//! Compiler context for input.

use std::collections::HashMap;
use std::fmt::Debug;
use std::path::Path;

use crate::types::NumberLit;

macro_rules! define_ctx {
    {
        $(
            $(#[$meta:meta])*
            $name:ident: $prop:ident => $unwrapped_t:ty
            $(; $(
                $prop2:ident => $unwrapped_t2:ty
            );* $(;)?)?
        ),* $(,)?
    } => {
        paste::paste! {
            /// Context for the input to the compiler. Similar to `rustc`'s TyCtxt.
            #[derive(Default, Debug)]
            pub struct Ctx {
                $(
                    pub(crate) [< $prop s >]: Vec<<$unwrapped_t as ToOwned>::Owned>,
                    pub(crate) [< $prop _map >]: HashMap<<$unwrapped_t as ToOwned>::Owned, usize>
                    $(
                        , $(
                            pub(crate) [< $prop2 s >]: Vec<<$unwrapped_t2 as ToOwned>::Owned>,
                            pub(crate) [< $prop2 _map >]: HashMap<<$unwrapped_t2 as ToOwned>::Owned, usize>
                        ),*
                    )?
                ),*
            }
            $(
                $(#[$meta])*
                #[derive(Clone, Copy, PartialEq, Eq, Hash)]
                pub struct $name {
                    index: usize,
                }
                impl Debug for $name {
                    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        f.debug_tuple(stringify!($name))
                            .field(&self.index)
                            .finish()
                    }
                }
            )*
            impl Ctx {
                /// Create a new, empty, [`Ctx`].
                pub fn new() -> Self {
                    Default::default()
                }
                $(
                    #[doc = concat!("Get the provided [`", stringify!($name),
                        "`]'s associated value, returning a [`", stringify!(
                            $unwrapped_t
                        ), "`].")
                    ]
                    pub fn [< get_ $prop >] (&self, val: $name) -> &$unwrapped_t {
                        &self.[< $prop s >] [val.index]
                    }
                    #[doc = concat!("Add a new [`", stringify!($unwrapped_t),
                        "`] or find an already existing one with the same value
                        and return a [`", stringify!($name), "`] reference to it.")]
                    pub fn [< add_ $prop >] (&mut self, $prop: <$unwrapped_t as ToOwned>::Owned $($(, $prop2: <$unwrapped_t2 as ToOwned>::Owned)*)?) -> $name {
                        if !self.[< $prop _map >].contains_key(&$prop) {
                            self.[< $prop s >].push($prop.clone());
                            self.[< $prop _map >].insert($prop.clone(), self.[< $prop s>].len()-1);
                            $(
                                $(
                                    self.[< $prop2 s >].push($prop2.clone());
                                    self.[< $prop2 _map >].insert($prop2.clone(), self.[< $prop2 s>].len()-1);
                                );*
                            )?
                        }
                        $name {
                            index: (*self.[< $prop _map >].get(&$prop).unwrap())
                        }
                    }
                    $(
                        $(
                            #[doc = concat!("Get the provided [`", stringify!($name),
                                "`]'s associated value, returning a [`", stringify!(
                                    $unwrapped_t2
                                ), "`].")
                            ]
                            pub fn [< get_ $prop2 >] (&self, val: $name) -> &$unwrapped_t2 {
                                &self.[< $prop2 s >] [val.index]
                            }
                        )*
                    )?
                )*
            }
        }
    }
}

define_ctx! {
    /// A lightweight reference to a file.
    FileRef: file => Path; file_content => str,
    /// A lightweight reference to the value of an ident.
    IdentRef: ident => str,
    /// A lightweight reference to a number literal.
    NumLitRef: num_lit => NumberLit,
    /// A lightweight reference to the value of a string literal.
    StrLitRef: string => str,
}
