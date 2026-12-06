// Embeds the app icon into the .exe (Explorer / taskbar).
fn main() {
    println!("cargo:rerun-if-changed=assets/zen65.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/zen65.ico");
        if let Err(e) = res.compile() {
            // ponytail: icon is cosmetic; don't fail the build if the resource compiler is missing.
            println!("cargo:warning=could not embed icon: {e}");
        }
    }
}
