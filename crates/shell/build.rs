//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("FileVersion", &format!("{}.0", env!("CARGO_PKG_VERSION")))
        .set("ProductVersion", env!("CARGO_PKG_VERSION"))
        .set("ProductName", "SmoothX")
        .set("FileDescription", "SmoothX")
        .set("CompanyName", env!("CARGO_PKG_AUTHORS"))
        .set("OriginalFilename", "smoothx.exe")
        .set("InternalName", "smoothx")
        .set("LegalCopyright", "Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
