# look_inside

Did you ever wonder how a Rust macro sees your data type?

Now you can find out with one simple derive macro...

But first, you need to add this crate to your dependencies in Cargo.toml:

```toml
[dependencies]
look_inside_derive = "0.2"
```

Then you simply derive `LookInside` on a `struct`, `enum`, or `union` and compile.  The build (`cargo build` or `cargo check`) fails on purpose: `LookInside` panics while compiling, and the error shows the `syn` syntax tree of your type.  Remove the derive and its `use` line when you have read it.  The error message holds a pretty-printed [`syn::DeriveInput`](https://docs.rs/syn/3/syn/struct.DeriveInput.html) (syn 3).  To see how a type expression such as `Box<dyn Fn()>` is parsed, make it a field, as in `#[derive(LookInside)] struct Probe(Box<dyn Fn()>);` (with the same `use` as below), and look under `ty`; you see it as written, not that type's own definition.

The [look_inside](https://crates.io/crates/look_inside) crate re-exports this derive as `look_inside::LookInside`; you can depend on that crate instead (its README has the dependency line).  Generics, lifetimes and attributes are allowed.  This crate needs Rust 1.71 or newer.

Put one example at a time in a file of your crate, such as `src/main.rs` beside its `fn main`, and
derive `LookInside` on one type at a time, so that the error shows one tree.

Struct example:

```rust,compile_fail
use look_inside_derive::LookInside;

#[derive(LookInside)]
struct MyStruct {
    oneThing: u8,
    twoThing: String,
    threeThing: Vec<u16>,
}
```

Enum example:

```rust,compile_fail
use look_inside_derive::LookInside;

#[derive(LookInside)]
enum MyEnum {
    variantOne(u8),
    variantTwo(u16),
    variantThree(u32),
}
```

Union example:

```rust,compile_fail
use look_inside_derive::LookInside;

#[derive(LookInside)]
union MyUnion {
    aU8: u8,
    aU16: u16,
    aU32: u32,
}
```

For those who want to understand how this all works...look at [`src/lib.rs`](https://github.com/CireSnave/look_inside_derive/blob/main/src/lib.rs).  There is literally NOTHING to this.  

If it's so simple, why did I make this crate?  Simple, I wanted to see inside MY types so I can make better derive macros.  Having this in a crate makes it easy to add it to any project I'm working on just long enough to inspect things and then remove it again.
