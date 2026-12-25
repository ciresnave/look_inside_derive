//! Builds a small crate that uses the derive and reads what the compiler prints.

use std::{fs, path::Path, process::Command};

#[test]
fn the_build_fails_and_prints_the_tree_of_each_type() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fixture");
    fs::create_dir_all(fixture.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"fixture\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
         [dependencies]\nlook_inside_derive = {{ path = '{}' }}\n\n[workspace]\n",
        root.display()
    );
    fs::write(fixture.join("Cargo.toml"), manifest).unwrap();
    fs::copy(root.join("Cargo.lock"), fixture.join("Cargo.lock")).unwrap();
    fs::write(
        fixture.join("src/lib.rs"),
        "use look_inside_derive::LookInside;\n\
         #[derive(LookInside)]\nstruct MyStruct { one_thing: u8 }\n\
         #[derive(LookInside)]\nenum MyEnum { VariantOne(u8) }\n\
         #[derive(LookInside)]\nunion MyUnion { a_u16: u16 }\n\
         #[derive(LookInside)]\n#[repr(C)]\nstruct Probe<'a, T> { borrowed: &'a T, boxed: Box<dyn Fn()> }\n\
         type Hidden = u64;\n\
         #[derive(LookInside)]\nstruct UsesAlias(Hidden);\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO"))
        .args(["check", "--offline", "--color", "never"])
        .current_dir(&fixture)
        .env("CARGO_TARGET_DIR", fixture.join("target"))
        .output()
        .unwrap();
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
