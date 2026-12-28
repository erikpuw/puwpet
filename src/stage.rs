//! Đưa hình con thú từ card đồ họa thẳng lên màn hình.
//! Không kéo hình về bộ nhớ: card đang bận việc khác thì con thú vẫn dời chỗ đều, chỉ dáng đổi chậm hơn.
use crate::dot;
use crate::follow::Follower;
use crate::render::Renderer;
use crate::rig::feet_below_center;
use crate::settings::Settings;
use crate::voice::Voice;
use windows::core::{Interface, Result};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Cỡ cửa sổ theo đơn vị khung xương: rộng hơn khung của con thú để bong bóng thoại có chỗ.
const ROOM: (f32, f32) = (190.0, 178.0);
/// Chờ khung trước lên màn hình lâu nhất chừng này mili giây, quá thì để lượt sau vẽ.
const PATIENCE: u32 = 8;

pub struct Stage {
    window: HWND,
    renderer: Renderer,
    composition: IDCompositionDevice,
    visual: IDCompositionVisual,
    /// Giữ để hình còn gắn với cửa sổ.
    _target: IDCompositionTarget,
    screen: Screen,
}

/// Hai tờ hình thay phiên nhau, đổi cỡ con thú thì làm mới.
struct Screen {
    width: u32,
    height: u32,
    scale: f32,
    swap: IDXGISwapChain1,
    view: ID3D11RenderTargetView,
    /// Báo khung trước đã lên màn hình, vẽ tiếp được.
    ready: HANDLE,
    /// Chỉ tạo khi con thú kêu lần đầu.
    voice: Option<Voice>,
}

impl Stage {
    /// `window` phải là cửa sổ không có mặt vẽ riêng (`WS_EX_NOREDIRECTIONBITMAP`).
    pub fn new(window: HWND, scale: f32) -> Result<Self> {
        unsafe {
            let renderer = Renderer::new()?;
            let composition: IDCompositionDevice = DCompositionCreateDevice(&renderer.device.cast::<IDXGIDevice>()?)?;
            let target = composition.CreateTargetForHwnd(window, true)?;
            let visual = composition.CreateVisual()?;
            let screen = Screen::new(&renderer, scale)?;
            target.SetRoot(&visual)?;
            let stage = Stage { window, renderer, composition, visual, _target: target, screen };
            stage.hang()?;
            Ok(stage)
        }
    }

    pub fn resize(&mut self, scale: f32) -> Result<()> {
        self.screen = unsafe { Screen::new(&self.renderer, scale)? };
        self.hang()
    }

    /// Gắn tờ hình đang dùng vào cửa sổ, cửa sổ vừa khít hình.
    fn hang(&self) -> Result<()> {
        unsafe {
            self.visual.SetContent(&self.screen.swap)?;
            self.composition.Commit()?;
            let (width, height) = (self.screen.width as i32, self.screen.height as i32);
            SetWindowPos(self.window, None, 0, 0, width, height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE)
        }
    }

    /// Dời con thú tới chỗ mới rồi vẽ dáng mới, `dot` là dấu chấm dưới bàn chân. Trả về `false` nếu card bận, chưa vẽ được.
    pub fn show(&mut self, cat: &Follower, chosen: Settings, dot: Option<[f32; 4]>) -> Result<bool> {
        let screen = &mut self.screen;
        unsafe {
            let at = screen.place(cat);
            // Lỗi thoáng qua khi màn hình khóa; khung sau sẽ dời lại.
            let _ = SetWindowPos(self.window, None, at.x, at.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            if WaitForSingleObject(screen.ready, PATIENCE) != WAIT_OBJECT_0 {
                return Ok(false);
            }
            self.renderer.dot = dot.unwrap_or_default();
            self.renderer.paint(&screen.view, &cat.anim, chosen.pet, (screen.width, screen.height), screen.scale, chosen.flat);
            if let Some(said) = cat.anim.voice() {
                if screen.voice.is_none() {
                    screen.voice = Some(Voice::new(&screen.swap.GetBuffer(0)?)?);
                }
                let voice = screen.voice.as_ref().unwrap();
                voice.draw((screen.width, screen.height), screen.scale, &cat.anim, chosen, said)?;
            }
            screen.swap.Present(0, DXGI_PRESENT(0)).ok()?;
        }
        Ok(true)
    }

    /// Dấu chấm ở đúng chỗ chuột, cùng cỡ với con trỏ thật. Con thú chưa chạy tới, chấm lọt ngoài khung thì không có.
    pub fn dot_at(&self, cat: &Follower, pointer: POINT, size: f32) -> Option<[f32; 4]> {
        let s = &self.screen;
        let place = s.place(cat);
        let x = (pointer.x - place.x) as f32 + 0.5 - s.width as f32 / 2.0;
        let y = s.height as f32 / 2.0 - (pointer.y - place.y) as f32 - 0.5;
        let edge = (dot::RADIUS + dot::RIM) / size * s.scale + 1.0;
        let inside = x.abs() + edge < s.width as f32 / 2.0 && y.abs() + edge < s.height as f32 / 2.0;
        inside.then_some([x / s.scale, y / s.scale, dot::RADIUS / size, dot::RIM / size])
    }
}

impl Screen {
    unsafe fn new(renderer: &Renderer, scale: f32) -> Result<Self> {
        let (width, height) = ((ROOM.0 * scale).round() as u32, (ROOM.1 * scale).round() as u32);
        let factory: IDXGIFactory2 = renderer.device.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: width,
            Height: height,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32,
            ..Default::default()
        };
        let swap = factory.CreateSwapChainForComposition(&renderer.device, &desc, None)?;
        let mut view = None;
        renderer.device.CreateRenderTargetView(&swap.GetBuffer::<ID3D11Texture2D>(0)?, None, Some(&mut view))?;
        let waitable: IDXGISwapChain2 = swap.cast()?;
        waitable.SetMaximumFrameLatency(1)?;
        let ready = waitable.GetFrameLatencyWaitableObject();
        Ok(Screen { width, height, scale, swap, view: view.unwrap(), ready, voice: None })
    }

    /// Góc trên bên trái của khung vẽ trên màn hình.
    fn place(&self, cat: &Follower) -> POINT {
        POINT {
            x: (cat.x - self.width as f32 / 2.0).round() as i32,
            y: (cat.y - self.height as f32 / 2.0 - feet_below_center() * self.scale).round() as i32,
        }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.ready) };
    }
}
