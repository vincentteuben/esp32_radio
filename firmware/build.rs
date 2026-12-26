fn main() {
    println!("cargo:rustc-link-search={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rerun-if-changed=bankoe.x");
    println!("cargo:rerun-if-changed=bankoe-memory.x");
}
