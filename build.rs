fn main() {
    println!("cargo::rustc-check-cfg=cfg(from_windows)");
    println!("cargo::rustc-check-cfg=cfg(from_unix)");

    if cfg!(windows) {
        println!("cargo:rustc-cfg=from_windows");
    }
    if cfg!(unix) {
        println!("cargo:rustc-cfg=from_unix");
    }
}
