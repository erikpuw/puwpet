//! Vẽ mèo bằng card đồ họa vào ảnh trong suốt.
use crate::pet::Pet;
use crate::pose::Animator;
use crate::rig::{self, Constants};
use windows::core::Result;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;

/// `ps` trong cat.hlsl chia mỗi điểm ảnh thành 2x2 ô cho mép và mắt không bị răng cưa.
pub(crate) const SUPER: u32 = 2;

struct Target {
    size: (u32, u32),
    texture: ID3D11Texture2D,
    view: ID3D11RenderTargetView,
    staging: ID3D11Texture2D,
}

pub struct Renderer {
    pub(crate) device: ID3D11Device,
    context: ID3D11DeviceContext,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    constants: ID3D11Buffer,
    target: Option<Target>,
    /// Dấu chấm nằm dưới bàn chân: vị trí, bán kính và viền theo đơn vị khung xương.
    pub dot: [f32; 4],
}

impl Renderer {
    pub fn new() -> Result<Self> {
        unsafe {
            let (mut device, mut context) = (None, None);
            // Card tích hợp hoặc rời đều được; máy không có card thì dùng bộ vẽ phần mềm.
            for kind in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
                let made = D3D11CreateDevice(
                    None,
                    kind,
                    HMODULE::default(),
                    // Chữ kêu vẽ bằng Direct2D lên cùng tờ hình.
                    D3D11_CREATE_DEVICE_SINGLETHREADED | D3D11_CREATE_DEVICE_BGRA_SUPPORT,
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
            let (device, context): (ID3D11Device, ID3D11DeviceContext) = (device.unwrap(), context.unwrap());
            let (mut vs, mut ps, mut constants) = (None, None, None);
            device.CreateVertexShader(include_bytes!(concat!(env!("OUT_DIR"), "/cat_vs.cso")), None, Some(&mut vs))?;
            device.CreatePixelShader(include_bytes!(concat!(env!("OUT_DIR"), "/cat_ps.cso")), None, Some(&mut ps))?;
            let desc = D3D11_BUFFER_DESC {
                ByteWidth: size_of::<Constants>() as u32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            };
            device.CreateBuffer(&desc, None, Some(&mut constants))?;
            Ok(Renderer { device, context, vs: vs.unwrap(), ps: ps.unwrap(), constants: constants.unwrap(), target: None, dot: [0.0; 4] })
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
            let (mut texture, mut staging, mut view) = (None, None, None);
            unsafe {
                self.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
                desc.Usage = D3D11_USAGE_STAGING;
                desc.BindFlags = 0;
                desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                self.device.CreateTexture2D(&desc, None, Some(&mut staging))?;
                let texture = texture.unwrap();
                self.device.CreateRenderTargetView(&texture, None, Some(&mut view))?;
                self.target = Some(Target { size, texture, view: view.unwrap(), staging: staging.unwrap() });
            }
        }
        Ok(self.target.as_ref().unwrap())
    }

    /// Vẽ con thú lên `view`, nền trong suốt.
    pub(crate) fn paint(&self, view: &ID3D11RenderTargetView, cat: &Animator, pet: Pet, (width, height): (u32, u32), scale: f32, flat: bool) {
        let mut constants = rig::build(cat, pet, width * SUPER, height * SUPER, scale * SUPER as f32, flat);
        constants.dot = self.dot;
        let c = &self.context;
        unsafe {
            c.UpdateSubresource(&self.constants, 0, None, (&raw const constants).cast(), 0, 0);
            c.OMSetRenderTargets(Some(&[Some(view.clone())]), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: width as f32, Height: height as f32, MaxDepth: 1.0, ..Default::default() }]));
            c.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.vs, None);
            c.PSSetShader(&self.ps, None);
            c.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            c.Draw(3, 0);
        }
    }

    /// Ghi ảnh BGRA đã nhân sẵn độ trong suốt vào `out`, dòng trên cùng trước. Phải chờ card vẽ xong, chỉ dùng cho hình xem trước.
    pub fn draw(&mut self, cat: &Animator, pet: Pet, width: u32, height: u32, flat: bool, out: &mut [u8]) -> Result<()> {
        assert_eq!(out.len(), (width * height * 4) as usize);
        self.target((width, height))?;
        let t = self.target.as_ref().unwrap();
        self.paint(&t.view, cat, pet, (width, height), width as f32 / rig::VIEW.0, flat);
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
