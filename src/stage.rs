//! Đưa hình con thú từ card đồ họa thẳng lên màn hình.
//! Không kéo hình về bộ nhớ: card đang bận việc khác thì con thú vẫn dời chỗ đều, chỉ dáng đổi chậm hơn.
use crate::dot;
use crate::follow::Follower;
use crate::render::Renderer;
use crate::rig::feet_below_center;
use crate::settings::Settings;
use crate::voice::Voice;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::Duration;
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
/// Chờ bộ vẽ gọn lâu nhất chừng này, quá thì cho con thú hiện trước bằng bộ vẽ nhanh.
const HEAD_START: Duration = Duration::from_millis(2500);

pub struct Stage {
    window: HWND,
    renderer: Renderer,
    composition: IDCompositionDevice,
    visual: IDCompositionVisual,
    /// Giữ để hình còn gắn với cửa sổ.
    _target: IDCompositionTarget,
    screen: Option<Screen>,
    /// Vị trí cửa sổ lần gần nhất, để tránh gọi SetWindowPos thừa khi đứng yên.
    last_pos: Option<POINT>,
    /// Bộ vẽ gọn đang chuẩn bị; có rồi thì thay cho bộ vẽ nhanh để trả lại bộ nhớ.
    lean: Option<Receiver<Renderer>>,
}

/// Hai tờ hình thay phiên nhau, đổi cỡ con thú thì làm mới.
struct Screen {
    width: u32,
    height: u32,
    scale: f32,
    swap: IDXGISwapChain1,
    /// Tờ sắp vẽ của `swap`.
    sheet: ID3D11Texture2D,
    /// Báo khung trước đã lên màn hình, vẽ tiếp được.
    ready: HANDLE,
    /// Chỉ tạo khi con thú kêu lần đầu, rồi giữ lại dùng tiếp: bỏ đi tạo lại thì mỗi lần kêu Windows giữ luôn hai handle.
    voice: Option<Voice>,
}

impl Stage {
    /// `window` phải là cửa sổ không có mặt vẽ riêng (`WS_EX_NOREDIRECTIONBITMAP`).
    pub fn new(window: HWND, scale: f32) -> Result<Self> {
        unsafe {
            let (give, take) = channel();
            std::thread::spawn(move || Renderer::lean().map(|lean| give.send(lean).ok()));
            let (renderer, lean) = match take.recv_timeout(HEAD_START) {
                Ok(lean) => (lean, None),
                Err(_) => (Renderer::new()?, Some(take)),
            };
            // Không gắn với card nào thì đổi bộ vẽ mới bỏ hẳn được bộ cũ.
            let composition: IDCompositionDevice = DCompositionCreateDevice(None)?;
            let target = composition.CreateTargetForHwnd(window, true)?;
            let visual = composition.CreateVisual()?;
            let screen = Screen::new(&renderer, scale)?;
            target.SetRoot(&visual)?;
            let stage = Stage { window, renderer, composition, visual, _target: target, screen: Some(screen), last_pos: None, lean };
            stage.hang()?;
            Ok(stage)
        }
    }

    pub fn resize(&mut self, scale: f32) -> Result<()> {
        self.renderer.clear_state();
        self.screen = None;
        self.last_pos = None;
        self.renderer.trim();
        self.screen = Some(unsafe { Screen::new(&self.renderer, scale)? });
        self.hang()
    }

    /// Trả bộ nhớ tạm khi con thú ngủ hoặc bị ẩn.
    pub fn trim(&self) {
        self.renderer.trim();
    }

    /// Gắn tờ hình đang dùng vào cửa sổ, cửa sổ vừa khít hình.
    fn hang(&self) -> Result<()> {
        let screen = self.screen.as_ref().unwrap();
        unsafe {
            self.visual.SetContent(&screen.swap)?;
            self.composition.Commit()?;
            let (width, height) = (screen.width as i32, screen.height as i32);
            SetWindowPos(self.window, None, 0, 0, width, height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE)
        }
    }

    /// Dời con thú tới chỗ mới rồi vẽ dáng mới, `dot` là dấu chấm dưới bàn chân. Trả về `false` nếu card bận, chưa vẽ được.
    pub fn show(&mut self, cat: &Follower, chosen: Settings, dot: Option<[f32; 4]>) -> Result<bool> {
        unsafe {
            let (at, scale, ready) = {
                let s = self.screen.as_ref().unwrap();
                (s.place(cat), s.scale, s.ready)
            };
            // Chỉ dời cửa sổ khi tọa độ thật sự đổi để không làm Windows vẽ lại tooltip dưới chuột.
            if self.last_pos != Some(at)
                && SetWindowPos(self.window, None, at.x, at.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE).is_ok()
            {
                self.last_pos = Some(at);
            }
            match self.lean.as_ref().map(Receiver::try_recv) {
                Some(Ok(lean)) => {
                    self.lean = None;
                    self.renderer.clear_state();
                    self.screen = None;
                    let screen = Screen::new(&lean, scale)?;
                    self.screen = Some(screen);
                    let quick = std::mem::replace(&mut self.renderer, lean);
                    // Vẽ xong mới gắn vào cửa sổ, con thú không chớp tắt.
                    self.draw(cat, chosen, dot)?;
                    self.hang()?;
                    // Bỏ bộ cũ phải chờ card dịch nốt, có khi mấy giây, nên không làm ở đây.
                    std::thread::spawn(move || {
                        drop(quick);
                        crate::render::clear_ram();
                    });
                    return Ok(true);
                }
                Some(Err(TryRecvError::Disconnected)) => self.lean = None,
                _ => {}
            }
            if WaitForSingleObject(ready, PATIENCE) != WAIT_OBJECT_0 {
                return Ok(false);
            }
        }
        self.draw(cat, chosen, dot)?;
        Ok(true)
    }

    fn draw(&mut self, cat: &Follower, chosen: Settings, dot: Option<[f32; 4]>) -> Result<()> {
        let screen = self.screen.as_mut().unwrap();
        self.renderer.dot = dot.unwrap_or_default();
        unsafe {
            let (width, height, scale) = (screen.width, screen.height, screen.scale);
            let said = cat.anim.voice();
            if let Some(said) = said {
                if screen.voice.is_none() {
                    screen.voice = Some(Voice::new((width, height)));
                }
                screen.voice.as_mut().unwrap().draw(scale, &cat.anim, chosen, said)?;
            }
            let note = said.and(screen.voice.as_ref()).map(Voice::pixels);
            self.renderer.paint(&screen.sheet, &cat.anim, chosen.pet, (width, height, scale), chosen.flat, note)?;
            screen.swap.Present(0, DXGI_PRESENT(0)).ok()
        }
    }

    /// Dấu chấm ở đúng chỗ chuột, cùng cỡ với con trỏ thật. Con thú chưa chạy tới, chấm lọt ngoài khung thì không có.
    pub fn dot_at(&self, cat: &Follower, pointer: POINT, size: f32) -> Option<[f32; 4]> {
        let s = self.screen.as_ref().unwrap();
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
        let sheet = swap.GetBuffer(0)?;
        let waitable: IDXGISwapChain2 = swap.cast()?;
        waitable.SetMaximumFrameLatency(1)?;
        let ready = waitable.GetFrameLatencyWaitableObject();
        Ok(Screen { width, height, scale, swap, sheet, ready, voice: None })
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
