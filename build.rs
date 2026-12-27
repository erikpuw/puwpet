//! Dịch sẵn mã tô hình và gắn biểu tượng vào file chạy.
use std::{env, fs, path::Path};
use windows::core::PCSTR;
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCompile, D3DCOMPILE_OPTIMIZATION_LEVEL3};

fn main() {
    println!("cargo:rerun-if-changed=src/cat.hlsl");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    winresource::WindowsResource::new()
        .set_icon_with_id("assets/icon.ico", "1")
        .set("FileDescription", "puwpet")
        .compile()
        .expect("gắn biểu tượng");
    let source = fs::read("src/cat.hlsl").expect("đọc src/cat.hlsl");
    let out = env::var("OUT_DIR").unwrap();
    for (entry, target, file) in [("vs\0", "vs_5_0\0", "cat_vs.cso"), ("ps\0", "ps_5_0\0", "cat_ps.cso")] {
        let (mut code, mut errors) = (None, None);
        let result = unsafe {
            D3DCompile(
                source.as_ptr().cast(),
                source.len(),
                PCSTR(c"cat.hlsl".as_ptr().cast()),
                None,
                None,
                PCSTR(entry.as_ptr()),
                PCSTR(target.as_ptr()),
                D3DCOMPILE_OPTIMIZATION_LEVEL3,
                0,
                &mut code,
                Some(&mut errors),
            )
        };
        if let Err(error) = result {
            let text = errors.map_or(String::new(), |e| unsafe {
                String::from_utf8_lossy(std::slice::from_raw_parts(e.GetBufferPointer().cast::<u8>(), e.GetBufferSize())).into_owned()
            });
            panic!("{entry}: {error}\n{text}");
        }
        let code = code.unwrap();
        let bytes = unsafe { std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize()) };
        fs::write(Path::new(&out).join(file), bytes).unwrap();
    }
}
