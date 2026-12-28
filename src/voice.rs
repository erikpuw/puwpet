//! Tiếng kêu hiện trong bong bóng thoại cạnh đầu khi ngồi lâu hay khi mèo được vuốt, viết theo ngôn ngữ đang chọn.
use crate::math::smooth;
use crate::pose::{Act, Animator};
use crate::rig;
use crate::settings::Settings;
use windows::core::{w, Result, HSTRING};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows_numerics::{Matrix3x2, Vector2};

const INK: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.29, g: 0.2, b: 0.18, a: 1.0 };
const PAPER: D2D1_COLOR_F = D2D1_COLOR_F { r: 1.0, g: 0.985, b: 0.96, a: 1.0 };

pub struct Voice {
    factory: ID2D1Factory,
    target: ID2D1RenderTarget,
    write: IDWriteFactory,
}

impl Voice {
    /// `page` là tờ hình con thú được vẽ lên.
    pub fn new(page: &IDXGISurface) -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
            let target = factory.CreateDxgiSurfaceRenderTarget(page, &D2D1_RENDER_TARGET_PROPERTIES { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, ..Default::default() })?;
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            // Vẽ theo nét thật, không làm tròn vị trí theo điểm ảnh, thì viền mỏng mới đều các phía.
            let exact = write.CreateCustomRenderingParams(1.8, 0.0, 0.0, DWRITE_PIXEL_GEOMETRY_FLAT, DWRITE_RENDERING_MODE_OUTLINE)?;
            target.SetTextRenderingParams(&exact);
            Ok(Voice { factory, target, write })
        }
    }

    /// Viết lên ảnh con thú vừa vẽ. `said` chạy từ 0 tới 1 trong lúc kêu, `scale` là số điểm ảnh trên mỗi đơn vị khung xương.
    pub fn draw(&self, (width, height): (u32, u32), scale: f32, cat: &Animator, chosen: Settings, said: f32) -> Result<()> {
        unsafe {
            let (width, height) = (width as f32, height as f32);
            let Settings { pet, language, .. } = chosen;
            // Thú cỡ nhỏ thì chữ vẫn phải đọc được.
            let size = (16.0 * scale).max(11.0);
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
            let word = if cat.act() == Act::Pet { language.purr() } else { language.voice(pet.is_dog()) };
            let text: Vec<u16> = word.encode_utf16().collect();
            let layout = self.write.CreateTextLayout(&text, &format, width, height)?;
            let mut room = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut room)?;

            // Bong bóng nằm phía lưng, chỗ trống cạnh tai, đuôi chỉ về phía đầu.
            let away = if cat.heading.cos() <= 0.0 { 1.0 } else { -1.0 };
            let (x, y) = rig::head(cat, pet);
            let (x, y) = (width / 2.0 + x * scale, height / 2.0 - y * scale);
            let line = (size * 0.1).max(1.0);
            let (w, h) = (room.width + size * 1.05, room.height + size * 0.2);
            let edge = line + 1.0;
            let left = (x + away * (15.0 * scale + w / 2.0) - w / 2.0).clamp(edge, (width - edge - w).max(edge));
            let top = (y - 27.0 * scale - h).max(edge);
            let (right, bottom) = (left + w, top + h);
            let tip = Vector2 { X: if away > 0.0 { left + w * 0.16 } else { right - w * 0.16 }, Y: bottom + size * 0.42 };

            // Bật ra hơi quá đà rồi về đúng cỡ, đung đưa nhẹ, hết lời thì thu lại chỗ đầu đuôi.
            let open = smooth(0.0, 0.09, said) * smooth(1.0, 0.93, said);
            let pop = open * (1.0 + 0.1 * smooth(0.03, 0.09, said) * smooth(0.18, 0.09, said));
            let tilt = away * (5.0 + 2.5 * (said * 14.0).sin()).to_radians();
            let (s, c) = (tilt.sin() * pop, tilt.cos() * pop);
            let about_tip = Matrix3x2 { M11: c, M12: s, M21: -s, M22: c, M31: tip.X - tip.X * c + tip.Y * s, M32: tip.Y - tip.X * s - tip.Y * c };

            let tail = self.factory.CreatePathGeometry()?;
            let path = tail.Open()?;
            let root = |k: f32| Vector2 { X: tip.X + away * size * k, Y: bottom - line };
            path.BeginFigure(root(0.12), D2D1_FIGURE_BEGIN_FILLED);
            path.AddLine(tip);
            path.AddLine(root(0.72));
            path.EndFigure(D2D1_FIGURE_END_CLOSED);
            path.Close()?;
            let round = D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left, top, right, bottom }, radiusX: h * 0.48, radiusY: h * 0.48 };
            let soft = self.factory.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { lineJoin: D2D1_LINE_JOIN_ROUND, ..Default::default() }, None)?;

            self.target.BeginDraw();
            self.target.SetTransform(&about_tip);
            let brush = self.target.CreateSolidColorBrush(&INK, None)?;
            // Tô viền cả hai mảnh trước, đổ nền sau thì chỗ nối không còn vạch.
            self.target.DrawRoundedRectangle(&round, &brush, line * 2.0, None);
            self.target.DrawGeometry(&tail, &brush, line * 2.0, &soft);
            brush.SetColor(&PAPER);
            self.target.FillRoundedRectangle(&round, &brush);
            self.target.FillGeometry(&tail, &brush, None);
            brush.SetColor(&INK);
            let area = D2D_RECT_F { left: left + (w - room.width) / 2.0, top: top + (h - room.height) / 2.0, right: right + size, bottom };
            self.target.DrawText(&text, &format, &area, &brush, D2D1_DRAW_TEXT_OPTIONS_NO_SNAP, DWRITE_MEASURING_MODE_NATURAL);
            self.target.EndDraw(None, None)?;
        }
        Ok(())
    }
}
