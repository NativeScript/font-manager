fn main() {
    // the runtime soname, so no fontconfig dev package is needed to link
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("ohos") {
        println!("cargo:rustc-link-lib=dylib:+verbatim=libfontconfig.so.1");
    }
    println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,libfontmanager.so");
}
