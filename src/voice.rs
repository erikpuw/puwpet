//! Tiếng kêu hiện thành chữ cạnh đầu khi ngồi lâu, viết theo ngôn ngữ đang chọn.
use crate::math::smooth;
use crate::pose::Animator;
use crate::rig;
use crate::settings::Settings;
use windows::core::{w, Result, HSTRING};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{GdiFlush, HDC};

const INK: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.2, g: 0.14, b: 0.12, a: 1.0 };
const RIM: D2D1_COLOR_F = D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };

pub struct Voice {
    target: ID2D1DCRenderTarget,
    write: IDWriteFactory,
}

impl Voice {
    pub fn new() -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
            let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, ..Default::default() })?;
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            // Vẽ theo nét thật, không làm tròn vị trí theo điểm ảnh, thì viền mỏng mới đều các phía.
            let exact = write.CreateCustomRenderingParams(1.8, 0.0, 0.0, DWRITE_PIXEL_GEOMETRY_FLAT, DWRITE_RENDERING_MODE_OUTLINE)?;
            target.SetTextRenderingParams(&exact);
            Ok(Voice { target, write })
        }
    }

    /// Viết lên ảnh con thú vừa vẽ. `said` chạy từ 0 tới 1 trong lúc kêu, `scale` là số điểm ảnh trên mỗi đơn vị khung xương.
    pub fn draw(&self, dc: HDC, (width, height): (u32, u32), scale: f32, cat: &Animator, chosen: Settings, said: f32) -> Result<()> {
        unsafe {
            let (width, height) = (width as f32, height as f32);
            let Settings { pet, language, .. } = chosen;
            // Thú cỡ nhỏ thì chữ vẫn phải đọc được.
            let size = (16.0 * scale).max(12.0);
            let format = self.write.CreateTextFormat(
                &HSTRING::from(language.font()),
                None,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!(""),
            )?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            let text: Vec<u16> = language.voice(pet.is_dog()).encode_utf16().collect();
            let layout = self.write.CreateTextLayout(&text, &format, width, height)?;
            let mut room = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut room)?;

            // Kêu về phía lưng, chỗ trống cạnh tai, rồi trôi nhẹ lên.
            let (x, y) = rig::head(cat, pet);
            let rim = size * 0.04;
            let beside = 19.0 * scale;
            let x = width / 2.0 + x * scale + if cat.heading.cos() <= 0.0 { beside } else { -beside - room.width };
            let y = height / 2.0 - (y + 24.0 + 6.0 * said) * scale - room.height;
            let x = x.clamp(rim, (width - rim - room.width).max(rim));
            let y = y.clamp(rim, (height - rim - room.height).max(rim));
            let fade = smooth(0.0, 0.12, said) * smooth(1.0, 0.75, said);

            let bounds = RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 };
            self.target.BindDC(dc, &bounds)?;
            self.target.BeginDraw();
            let brush = self.target.CreateSolidColorBrush(&RIM, None)?;
            brush.SetOpacity(fade);
            let write = |dx: f32, dy: f32| {
                let area = D2D_RECT_F { left: x + dx, top: y + dy, right: x + dx + room.width + 1.0, bottom: y + dy + room.height };
                self.target.DrawText(&text, &format, &area, &brush, D2D1_DRAW_TEXT_OPTIONS_NO_SNAP, DWRITE_MEASURING_MODE_NATURAL);
            };
            // Viền trắng để đọc được trên nền tối.
            for i in 0..12 {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 12.0).sin_cos();
                write(c * rim, s * rim);
            }
            brush.SetColor(&INK);
            write(0.0, 0.0);
            self.target.EndDraw(None, None)?;
            let _ = GdiFlush();
        }
        Ok(())
    }
}
