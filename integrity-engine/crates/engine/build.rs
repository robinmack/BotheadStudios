//! ★ **The key of the plants' counted table** (docs/46 row 118, 2026-12-28). The table a page is
//! given at build time (`terra::canopy::pack`) is refused unless it was counted from the same
//! inputs this build would count from. Those inputs are files: the count's own code, the code
//! that makes a kind's mesh, the materials and the compiled assemblies. Their hash is made here,
//! once, for the page's build and for the tool that counts the table alike, as
//! `CANOPY_INPUTS_KEY`. (The meshes' own bytes are not hashed: a page and a native tool may
//! differ in the last bit of a sine, and a key that turned on that would refuse a right table.)
use std::path::{Path, PathBuf};

/// The files the table is counted from, about this crate's directory.
const INPUTS: &[&str] = &[
    "src/terra/canopy.rs",
    "src/terra/flora.rs",
    "src/assembly.rs",
    "src/mesher.rs",
    "src/materials.rs",
    "../../data/materials.json",
    "../../assets/assemblies/compiled",
];

fn fnv(seed: u64, bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ seed;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn main() {
    let mut files: Vec<PathBuf> = Vec::new();
    for input in INPUTS {
        println!("cargo:rerun-if-changed={input}");
        let path = Path::new(input);
        if path.is_dir() {
            let mut inside: Vec<PathBuf> = std::fs::read_dir(path)
                .expect("a directory of inputs")
                .map(|e| e.expect("an entry").path())
                .filter(|p| p.is_file())
                .collect();
            inside.sort();
            files.extend(inside);
        } else {
            files.push(path.to_path_buf());
        }
    }
    let (mut a, mut b) = (0u64, 0u64);
    for file in files {
        let name = file
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        a = fnv(a, name.as_bytes());
        a = fnv(a, &bytes);
        b = fnv(b ^ 0x9e37_79b9_7f4a_7c15, &bytes);
        b = fnv(b, name.as_bytes());
    }
    println!("cargo:rustc-env=CANOPY_INPUTS_KEY={a:016x}{b:016x}");
}
