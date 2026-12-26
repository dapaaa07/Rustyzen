use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/app_release.rc");
    println!("cargo:rerun-if-changed=assets/app_release.manifest");
    println!("cargo:rerun-if-changed=assets/icons/app.ico");

    let profile = env::var("PROFILE").unwrap_or_default();
    let rc_file = if profile == "release" {
        "assets/app_release.rc"
    } else {
        "assets/app.rc"
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let obj_path = out_dir.join("app_res.o");

    if let Ok(status) = Command::new("windres")
        .args([rc_file, "-O", "coff", "-o"])
        .arg(&obj_path)
        .status()
    {
        if status.success() {
            println!("cargo:rustc-link-arg={}", obj_path.display());
        }
    }

    // Copy bin/* next to the built executable
    println!("cargo:rerun-if-changed=bin");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let src_bin = manifest_dir.join("bin");
    if let Some(target_dir) = out_dir
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "release" || n == "debug"))
    {
        let dst_bin = target_dir.join("bin");
        let _ = fs::create_dir_all(&dst_bin);
        if let Ok(entries) = fs::read_dir(&src_bin) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    if let Some(name) = p.file_name() {
                        let _ = fs::copy(&p, dst_bin.join(name));
                    }
                }
            }
        }
    }
}
