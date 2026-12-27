use flate2::Compression;
use flate2::write::GzEncoder;
use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-env-changed=PUWPET_PAYLOAD");
    let app = env::var_os("PUWPET_PAYLOAD").map(PathBuf::from);
    let app = app.map_or_else(Vec::new, |exe| {
        println!("cargo:rerun-if-changed={}", exe.display());
        fs::read(&exe).expect("read PUWPET_PAYLOAD")
    });
    let mut encoder = GzEncoder::new(
        File::create(out_dir.join("payload.gz")).expect("create payload"),
        Compression::best(),
    );
    encoder.write_all(&app).expect("compress payload");
    encoder.finish().expect("finalize payload");

    println!("cargo:rerun-if-changed=../assets/icon.ico");
    println!("cargo:rerun-if-changed=setup.manifest");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon_with_id("../assets/icon.ico", "101")
        .set_manifest_file("setup.manifest")
        .set("CompanyName", "erikpuw")
        .set("ProductName", "puwpet")
        .set("FileDescription", "puwpet Setup")
        .set("InternalName", "puwpet-setup")
        .set("OriginalFilename", "puwpet-setup.exe");
    resource.compile().expect("embed icon and manifest");
}
