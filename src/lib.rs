//! See the README: the `LookInside` derive fails the build and prints your type's syntax tree.

use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(LookInside)]
pub fn look_inside(input: TokenStream) -> TokenStream {
    // Parse the input tokens into a syntax tree
    let input = parse_macro_input!(input as DeriveInput);

    panic!("{:#?}", input);
}

/// Checks that the README examples fail to build, as they say.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
