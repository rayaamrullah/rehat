use std::{env, path::Path, process::Command};

/// Menyematkan ikon dan manifest.
fn main() {
    println!("cargo:rerun-if-changed=aset");
    let keluar = env::var("OUT_DIR").unwrap();
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        let res = Path::new(&keluar).join("rehat.o");
        let windres = env::var("WINDRES").unwrap_or("windres".into());
        assert!(Command::new(windres).args(["aset/rehat.rc", "-O", "coff", "-o"]).arg(&res).status().expect("butuh windres (MinGW)").success());
        println!("cargo:rustc-link-arg-bins={}", res.display());
        println!("cargo:rustc-link-arg-bins=-mwindows");
    }
}
