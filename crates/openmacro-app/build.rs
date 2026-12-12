// OpenMacro supports Android 8 (API 26). Some NDK drivers emit RELR when
// dx picks a newer linker target. The older loader skips those relocations
// and crashes before main. Android packed relocations work from API 23.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo::rustc-link-arg=-Wl,--pack-dyn-relocs=android");
    }
}
