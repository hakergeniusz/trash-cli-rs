//! Build script that exposes a single cfg flag for the platforms where the
//! `trash` crate offers its `os_limited` module (listing, restoring and
//! purging trashed items).

fn main() {
    println!("cargo::rustc-check-cfg=cfg(trash_os_limited)");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_family = std::env::var("CARGO_CFG_TARGET_FAMILY").unwrap_or_default();

    // Mirrors the cfg guard of `trash::os_limited`: Windows and every Unix
    // except the Apple mobile and desktop targets.
    let apple_only = matches!(target_os.as_str(), "macos" | "ios" | "android");
    if target_os == "windows" || (target_family == "unix" && !apple_only) {
        println!("cargo::rustc-cfg=trash_os_limited");
    }
}
