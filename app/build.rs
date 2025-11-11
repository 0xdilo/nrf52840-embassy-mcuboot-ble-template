use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn linker_data() -> &'static [u8] {
    #[cfg(feature = "baremetal")]
    return include_bytes!("memory-bm.x");
    #[cfg(not(feature = "baremetal"))]
    return include_bytes!("memory-img.x");
}

fn linker_file() -> &'static str {
    #[cfg(feature = "baremetal")]
    return "memory-bm.x";
    #[cfg(not(feature = "baremetal"))]
    return "memory-img.x";
}

fn main() {
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    File::create(out.join("memory.x"))
        .unwrap()
        .write_all(linker_data())
        .unwrap();

    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed={}", linker_file());

    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
}
