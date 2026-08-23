use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let libmpv_dir = manifest_dir.join("libmpv");
    let dll_path = libmpv_dir.join("libmpv-2.dll");

    if !dll_path.exists() {
        panic!(
            "libmpv-2.dll not found at {}\n\
             Download from: https://sourceforge.net/projects/mpv-player-windows/files/libmpv/",
            dll_path.display()
        );
    }

    println!("cargo:rustc-link-search=native={}", libmpv_dir.display());

    // Copy DLL next to the executable for runtime
    // OUT_DIR is like target/<target>/build/<crate>-<hash>/out
    // We need to go up to target/<target>/<profile>/
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile = if env::var("PROFILE").unwrap_or_default() == "release" {
        "release"
    } else {
        "debug"
    };

    // Navigate from OUT_DIR to the profile directory
    // OUT_DIR: target/x86_64-pc-windows-msvc/debug/build/iplayer-<hash>/out
    // Target:  target/x86_64-pc-windows-msvc/debug/
    if let Some(build_dir) = out_dir.ancestors().find(|p| p.ends_with("build")) {
        if let Some(target_profile) = build_dir.parent() {
            let dst_dll = target_profile.join("libmpv-2.dll");
            if !dst_dll.exists() {
                let _ = fs::copy(&dll_path, &dst_dll);
            }
        }
    }
}
