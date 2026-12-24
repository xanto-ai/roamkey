use shadow_rs::ShadowBuilder;

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let native = ["drop.m", "finder.m", "window.m"].map(|f| format!("src/file_transfer/{f}"));
        for file in &native {
            println!("cargo:rerun-if-changed={file}");
        }
        cc::Build::new()
            .files(&native)
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .compile("roamkey_drop");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=CoreText");
        println!("cargo:rustc-link-lib=framework=QuartzCore");
        println!("cargo:rustc-link-lib=framework=UniformTypeIdentifiers");
        println!("cargo:rustc-link-lib=framework=ApplicationServices");
    }
    ShadowBuilder::builder()
        .deny_const(Default::default())
        .build()
        .expect("shadow build");
}
