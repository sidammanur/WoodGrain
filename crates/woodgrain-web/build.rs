//! Copies the router's source so the browser can run it, changing one thing: work that it
//! gives to threads is done in turn, because a plain web page cannot start threads.

use std::{env, fs, path::Path};

fn main() {
    let from = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../woodgrain-core/src");
    let to = Path::new(&env::var("OUT_DIR").unwrap()).join("router");
    fs::create_dir_all(&to).unwrap();
    println!("cargo::rerun-if-changed={}", from.display());
    let mut modules = String::new();
    for name in [
        "baseline45",
        "choose",
        "cut",
        "extract",
        "field",
        "geometry",
        "mesh",
        "route",
        "rubber",
        "sides",
        "turn",
    ] {
        let source = fs::read_to_string(from.join(format!("{name}.rs"))).unwrap();
        // The router's tests run in its own crate.
        let source = source.split("#[cfg(test)]").next().unwrap();
        let mut source = source.replace("std::thread::scope", "crate::in_turn::scope");
        match name {
            "sides" => source += include_str!("src/first.rs"),
            "rubber" => source += include_str!("src/drawn.rs"),
            _ => {}
        }
        let file = to.join(format!("{name}.rs"));
        fs::write(&file, source).unwrap();
        modules += &format!("#[path = {file:?}]\n#[allow(dead_code)]\nmod {name};\n");
    }
    fs::write(to.join("modules.rs"), modules).unwrap();
}
