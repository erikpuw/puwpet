//! Gắn biểu tượng vào file chạy.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    winresource::WindowsResource::new()
        .set_icon_with_id("assets/icon.ico", "1")
        .set("FileDescription", "puwpet")
        .compile()
        .expect("gắn biểu tượng");
}
