use std::path::Path;
use std::process::Command;

/// The loader stubs are Windows exes that loader.rs embeds with include_bytes!.
/// They are built from loader/src with MinGW-w64 instead of being committed.
fn build_loader_stubs() {
    println!("cargo:rerun-if-changed=../loader/src/mythix_loader.c");
    println!("cargo:rerun-if-changed=../loader/src/Makefile");
    let exes = ["../loader/mythix_loader.exe", "../loader/mythix_loader_32.exe"];
    let missing = exes.iter().any(|p| !Path::new(p).exists());
    let ok = Command::new("make")
        .args(["-C", "../loader/src"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        if missing {
            panic!(
                "could not build the loader stubs. Install the MinGW-w64 cross \
                 compilers (Debian/Ubuntu: gcc-mingw-w64, Arch: mingw-w64-gcc) \
                 and run `npm run build:loader`."
            );
        }
        println!("cargo:warning=loader stubs not rebuilt (MinGW-w64 missing?), using the existing exes");
    }
}

fn main() {
    // Compile block_hidraw.so — blocks /dev/hidraw* access so winebus
    // uses SDL (which supports rumble) instead of hidraw (which doesn't).
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let status = Command::new("gcc")
        .args(["-shared", "-fPIC", "-O2",
               "-o", &format!("{out_dir}/block_hidraw.so"),
               "lib/block_hidraw.c", "-ldl"])
        .status()
        .expect("failed to compile block_hidraw.so");
    assert!(status.success(), "gcc failed to compile block_hidraw.so");
    println!("cargo:rerun-if-changed=lib/block_hidraw.c");

    build_loader_stubs();

    tauri_build::build()
}
