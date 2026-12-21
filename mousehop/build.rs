use shadow_rs::ShadowBuilder;

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let native = "src/file_transfer/drop.m";
        println!("cargo:rerun-if-changed={native}");
        cc::Build::new()
            .file(native)
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .compile("mousehop_drop");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=CoreText");
        println!("cargo:rustc-link-lib=framework=UniformTypeIdentifiers");
        println!("cargo:rustc-link-lib=framework=ApplicationServices");
    }
    ShadowBuilder::builder()
        .deny_const(Default::default())
        .build()
        .expect("shadow build");
}
