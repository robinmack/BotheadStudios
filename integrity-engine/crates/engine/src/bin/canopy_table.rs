//! ★ **Counts the plants' table at build time and writes it where the page asks for it**
//! (docs/46 row 118, 2026-12-28): `<directory>/<key>.bin`, the key being the hash of what
//! the table is counted from (`terra::canopy::key`). A table already there under this
//! build's key is left as it is; tables under any other key are removed, since no build
//! that will be served asks for them. `web/package.json`'s `build` runs this.
//!
//! Usage: `cargo run --release -p engine --bin canopy_table -- <directory>`
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("the directory to write the table into");
    let dir = std::path::Path::new(&dir);
    std::fs::create_dir_all(dir).expect("the directory");
    let kinds = engine::canopy_table_key();
    let ours = dir.join(format!("{kinds}.bin"));
    for entry in std::fs::read_dir(dir)
        .expect("the directory read")
        .flatten()
    {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "bin") && path != ours {
            std::fs::remove_file(&path).expect("a table of another build removed");
            println!("canopy table: removed {} (another build's)", path.display());
        }
    }
    if ours.exists() {
        println!("canopy table: {} is this build's already", ours.display());
        return;
    }
    let began = std::time::Instant::now();
    let (key, file) = engine::canopy_table_file();
    assert_eq!(key, kinds);
    std::fs::write(&ours, &file).expect("the table written");
    println!(
        "canopy table: counted in {:.1} s, {} bytes, {}",
        began.elapsed().as_secs_f64(),
        file.len(),
        ours.display()
    );
}
