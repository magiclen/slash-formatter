fn main() {
    println!("cargo::rustc-check-cfg=cfg(from_windows)");

    if cfg!(windows) {
        println!("cargo:rustc-cfg=from_windows");
    }
}
