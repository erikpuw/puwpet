//! Vẽ mèo bằng card đồ họa vào ảnh trong suốt.
use crate::pet::Pet;
use crate::pose::Animator;
use crate::rig;
use puw3d_engine::{Engine, Motion};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::{Interface, Result};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice3;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};

/// Bộ vẽ gọn đã dịch xong mã vẽ, từ đó dựng thêm bộ nữa là có ngay.
static LEAN_READY: AtomicBool = AtomicBool::new(false);

struct Target {
    size: (u32, u32),
    texture: ID3D11Texture2D,
    staging: ID3D11Texture2D,
}

pub struct Renderer {
    pub(crate) device: ID3D11Device,
    context: ID3D11DeviceContext,
    engine: Engine,
    target: Option<Target>,
    /// Dấu chấm nằm dưới bàn chân: vị trí, bán kính và viền theo đơn vị khung xương.
    pub dot: [f32; 4],
}

// Card chỉ cho một luồng dùng mỗi lúc; bộ vẽ dựng ở luồng khác được trao hẳn sang rồi mới dùng.
unsafe impl Send for Renderer {}

impl Renderer {
    pub fn new() -> Result<Self> {
        Self::build(LEAN_READY.load(Ordering::Relaxed))
    }

    /// Bộ vẽ gọn, đã dịch xong mã vẽ. Lần đầu sau khi cài phải chờ vài giây, nên gọi ở luồng riêng.
    pub fn lean() -> Result<Self> {
        let mut renderer = Self::build(true)?;
        // Có vẽ thì card mới dịch, nên vẽ luôn cả bàn phím và tờ bong bóng thoại.
        let mut cat = Animator::new(0.0);
        cat.desk = 1.0;
        renderer.target((16, 16))?;
        let sheet = renderer.target.as_ref().unwrap().texture.clone();
        renderer.paint(&sheet, &cat, Pet::Siamese, (16, 16, 0.1), false, Some(&[0; 16 * 16 * 4]))?;
        renderer.target = None;
        renderer.trim();
        LEAN_READY.store(true, Ordering::Relaxed);
        Ok(renderer)
    }

    /// Để mặc thì card dịch vội cho kịp vẽ, rồi ngầm dịch lại cho kỹ và giữ luôn bộ nhớ đã dùng.
    /// `lean` thì dịch một lần cho xong: chờ lâu hơn nhưng sau đó không tốn thêm gì.
    fn build(lean: bool) -> Result<Self> {
        let patient = if lean { D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS } else { D3D11_CREATE_DEVICE_FLAG(0) };
        unsafe {
            let (mut device, mut context) = (None, None);
            // Card tích hợp hoặc rời đều được; máy không có card thì dùng bộ vẽ phần mềm.
            for kind in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
                let made = D3D11CreateDevice(
                    None,
                    kind,
                    HMODULE::default(),
                    D3D11_CREATE_DEVICE_SINGLETHREADED | D3D11_CREATE_DEVICE_BGRA_SUPPORT | patient,
                    Some(&[D3D_FEATURE_LEVEL_11_0]),
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    Some(&mut context),
                );
                if made.is_ok() {
                    break;
                }
                if kind == D3D_DRIVER_TYPE_WARP {
                    made?;
                }
            }
            let (device, context) = (device.unwrap(), context.unwrap());
            let engine = Engine::new(&device, &context)?;
            Ok(Renderer { device, context, engine, target: None, dot: [0.0; 4] })
        }
    }

    fn target(&mut self, size: (u32, u32)) -> Result<&Target> {
        if self.target.as_ref().is_none_or(|t| t.size != size) {
            let mut desc = D3D11_TEXTURE2D_DESC {
                Width: size.0,
                Height: size.1,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                ..Default::default()
            };
            let (mut texture, mut staging) = (None, None);
            unsafe {
                self.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
                desc.Usage = D3D11_USAGE_STAGING;
                desc.BindFlags = 0;
                desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                self.device.CreateTexture2D(&desc, None, Some(&mut staging))?;
                self.target = Some(Target { size, texture: texture.unwrap(), staging: staging.unwrap() });
            }
        }
        Ok(self.target.as_ref().unwrap())
    }

    /// Bỏ gắn tờ hình và shader khỏi context trước khi hủy SwapChain.
    pub(crate) fn clear_state(&self) {
        unsafe { self.context.ClearState() };
    }

    /// Trả bộ nhớ tạm mà driver card đồ họa còn giữ, rồi xả working set về Windows.
    pub(crate) fn trim(&self) {
        unsafe {
            self.context.ClearState();
            self.context.Flush();
            if let Ok(dxgi) = self.device.cast::<IDXGIDevice3>() {
                dxgi.Trim();
            }
        }
        clear_ram();
    }

    /// Vẽ con thú lên `sheet`, nền trong suốt; `note` là tờ hình bong bóng thoại dán lên trên.
    pub(crate) fn paint(&mut self, sheet: &ID3D11Texture2D, cat: &Animator, pet: Pet, (width, height, scale): (u32, u32, f32), flat: bool, note: Option<&[u8]>) -> Result<()> {
        let mut frame = rig::build(cat, pet, width, height, scale, flat);
        frame.dot = self.dot;
        self.engine.draw(&frame, Motion { time: cat.clock, speed: cat.travel }, sheet, (width, height), note)
    }

    /// Ghi ảnh BGRA đã nhân sẵn độ trong suốt vào `out`, dòng trên cùng trước. Phải chờ card vẽ xong, chỉ dùng cho hình xem trước.
    pub fn draw(&mut self, cat: &Animator, pet: Pet, width: u32, height: u32, flat: bool, out: &mut [u8]) -> Result<()> {
        assert_eq!(out.len(), (width * height * 4) as usize);
        self.target((width, height))?;
        let sheet = self.target.as_ref().unwrap().texture.clone();
        self.paint(&sheet, cat, pet, (width, height, width as f32 / rig::VIEW.0), flat, None)?;
        let t = self.target.as_ref().unwrap();
        let c = &self.context;
        unsafe {
            c.CopyResource(&t.staging, &t.texture);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            c.Map(&t.staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            let source = std::slice::from_raw_parts(map.pData.cast::<u8>(), (map.RowPitch * height) as usize);
            for (to, from) in out.chunks_exact_mut((width * 4) as usize).zip(source.chunks(map.RowPitch as usize)) {
                to.copy_from_slice(&from[..to.len()]);
            }
            c.Unmap(&t.staging, 0);
        }
        Ok(())
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.trim();
    }
}

/// Nhờ Windows thu hồi ngay phần RAM không còn dùng (ví dụ sau khi dịch shader xong).
pub(crate) fn clear_ram() {
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}
