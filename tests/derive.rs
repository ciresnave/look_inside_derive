//! Builds a small crate that uses the derive and reads what the compiler prints.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

/// Runs `cargo check` on a crate called `name` that depends on this one.
fn check(name: &str, source: &str) -> Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(fixture.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"fixture\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
         [dependencies]\nlook_inside_derive = {{ path = '{}' }}\n\n[workspace]\n",
        root.display()
    );
    fs::write(fixture.join("Cargo.toml"), manifest).unwrap();
    fs::copy(root.join("Cargo.lock"), fixture.join("Cargo.lock")).unwrap();
    fs::write(fixture.join("src/lib.rs"), source).unwrap();

    Command::new(env!("CARGO"))
        .args(["check", "--offline", "--color", "never"])
        .current_dir(&fixture)
        .env("CARGO_TARGET_DIR", fixture.join("target"))
        .output()
        .unwrap()
}

#[test]
fn the_build_fails_and_prints_the_tree_of_each_type() {
    let output = check(
        "fixture",
        "use look_inside_derive::LookInside;\n\
         #[derive(LookInside)]\nstruct MyStruct { one_thing: u8 }\n\
         #[derive(LookInside)]\nenum MyEnum { VariantOne(u8) }\n\
         #[derive(LookInside)]\nunion MyUnion { a_u16: u16 }\n\
         #[derive(LookInside)]\n#[repr(C)]\nstruct Probe<'a, T> { borrowed: &'a T, boxed: Box<dyn Fn()> }\n\
         type Hidden = u64;\n\
         #[derive(LookInside)]\nstruct UsesAlias(Hidden);\n",
    );
    let printed = String::from_utf8_lossy(&output.stderr);

    assert!(!output.status.success(), "{printed}");
    assert!(!printed.contains("\"u64\""), "{printed}");
    for expected in [
        "proc-macro derive panicked",
        "DeriveInput {",
        "\"MyStruct\"",
        "\"one_thing\"",
        "Data::Struct",
        "\"MyEnum\"",
        "\"VariantOne\"",
        "Data::Enum",
        "\"MyUnion\"",
        "\"a_u16\"",
        "Data::Union",
        "\"Probe\"",
        "Lifetime",
        "\"repr\"",
        "\"Box\"",
        // An alias is shown as written, not as what it stands for.
        "\"Hidden\"",
        // Pretty-printed: one member to a line.
        "DeriveInput {\n",
    ] {
        assert!(printed.contains(expected), "missing {expected}:\n{printed}");
    }
}

#[test]
fn each_readme_example_fails_only_because_of_the_derive() {
    let readme = include_str!("../README.md").replace('\r', "");
    let examples: Vec<&str> = readme
        .split("```rust,compile_fail\n")
        .skip(1)
        .map(|rest| rest.split("```").next().unwrap())
        .collect();
    assert_eq!(examples.len(), 3);

    for (number, example) in examples.iter().enumerate() {
        let output = check(&format!("readme-{number}"), example);
        let printed = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{printed}");
        assert!(printed.contains("proc-macro derive panicked"), "{printed}");
        // The panic, and cargo saying that the crate did not compile.
        let errors = printed.lines().filter(|l| l.starts_with("error"));
        assert_eq!(errors.count(), 2, "{printed}");
    }
}

#[test]
fn the_readme_asks_for_this_version() {
    let line = concat!(
        "look_inside_derive = \"",
        env!("CARGO_PKG_VERSION_MAJOR"),
        ".",
        env!("CARGO_PKG_VERSION_MINOR"),
        "\""
    );
    assert!(
        include_str!("../README.md").contains(line),
        "missing {line}"
    );
}
