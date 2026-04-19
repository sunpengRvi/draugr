use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let linker_script = if cfg!(feature = "qemu") {
        "linker-qemu.ld"
    } else if cfg!(feature = "sifive") {
        "linker-sifive.ld"
    } else {
        "linker-qemu.ld"
    };

    fs::copy(linker_script, out_dir.join("linker.ld"))
        .expect("Failed to copy linker script");

    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rerun-if-changed=linker-qemu.ld");
    println!("cargo:rerun-if-changed=linker-sifive.ld");
    println!("cargo:rerun-if-changed=build.rs");
}
