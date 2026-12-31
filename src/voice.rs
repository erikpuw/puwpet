//! Tiếng kêu hiện trong bong bóng thoại cạnh đầu khi ngồi lâu hay khi mèo được vuốt, viết theo ngôn ngữ đang chọn.
//! Tự tô trong RAM: Direct2D mở thêm cả một bộ vẽ, giữ luôn hơn chục MB chỉ cho vài chữ.
use crate::math::smooth;
use crate::pose::{Act, Animator};
use crate::rig;
use crate::settings::Settings;
use windows::core::{Result, HSTRING};
use windows::Win32::Foundation::{COLORREF, SIZE};
use windows::Win32::Graphics::Gdi::*;

const INK: [f32; 3] = [0.29, 0.2, 0.18];
const PAPER: [f32; 3] = [1.0, 0.985, 0.96];
/// Chữ vẽ to gấp chừng này rồi thu lại, nên nghiêng vẫn mịn.
const FINE: i32 = 4;

/// Chữ đã vẽ sẵn: mỗi điểm một độ đậm.
struct Ink {
    word: &'static str,
    font: &'static str,
    size: f32,
    width: usize,
    height: usize,
    dots: Vec<u8>,
}

impl Ink {
    unsafe fn new(word: &'static str, font: &'static str, size: f32) -> Result<Self> {
        let dc = CreateCompatibleDC(None);
        let face = CreateFontW(
            -(size * FINE as f32).round() as i32,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_TT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FF_DONTCARE.0 as u32,
            &HSTRING::from(font),
        );
        let old_face = SelectObject(dc, face.into());
        let text: Vec<u16> = word.encode_utf16().collect();
        let mut room = SIZE::default();
        let _ = GetTextExtentPoint32W(dc, &text, &mut room);
        let (width, height) = (room.cx.max(1), room.cy.max(1));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Âm là dòng trên cùng trước.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let made = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0);
        let dots = made.map(|page| {
            let old_page = SelectObject(dc, page.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0xFFFFFF));
            let _ = TextOutW(dc, 0, 0, &text);
            // Chờ GDI ghi xong rồi mới đọc.
            let _ = GdiFlush();
            let dots = std::slice::from_raw_parts(bits.cast::<u32>(), (width * height) as usize).iter().map(|p| (p >> 8) as u8).collect();
            SelectObject(dc, old_page);
            let _ = DeleteObject(page.into());
            dots
        });
        SelectObject(dc, old_face);
        let _ = DeleteObject(face.into());
        let _ = DeleteDC(dc);
        Ok(Ink { word, font, size, width: width as usize, height: height as usize, dots: dots? })
    }

    /// Bề rộng và cao theo điểm ảnh thật.
    fn room(&self) -> (f32, f32) {
        (self.width as f32 / FINE as f32, self.height as f32 / FINE as f32)
    }

    /// Độ đậm 0..1 ở chỗ `x`, `y` tính theo điểm ảnh thật.
    fn at(&self, x: f32, y: f32) -> f32 {
        let (x, y) = ((x * FINE as f32).floor(), (y * FINE as f32).floor());
        if x < 0.0 || y < 0.0 || x >= self.width as f32 || y >= self.height as f32 {
            return 0.0;
        }
        self.dots[y as usize * self.width + x as usize] as f32 / 255.0
    }
}

/// Khoảng cách tới hình chữ nhật bo góc, tâm ở gốc; âm là bên trong.
fn slab((x, y): (f32, f32), (w, h): (f32, f32), round: f32) -> f32 {
    let (x, y) = (x.abs() - w + round, y.abs() - h + round);
    x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - round
}

/// Khoảng cách tới tam giác; âm là bên trong.
fn wedge(p: (f32, f32), corners: [(f32, f32); 3]) -> f32 {
    let (mut near, mut left, mut right) = (f32::MAX, true, true);
    for k in 0..3 {
        let (a, b) = (corners[k], corners[(k + 1) % 3]);
        let (e, v) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
        let t = ((v.0 * e.0 + v.1 * e.1) / (e.0 * e.0 + e.1 * e.1)).clamp(0.0, 1.0);
        near = near.min((v.0 - e.0 * t).hypot(v.1 - e.1 * t));
        let side = e.0 * v.1 - e.1 * v.0;
        left &= side >= 0.0;
        right &= side <= 0.0;
    }
    if left || right { -near } else { near }
}

/// Tờ hình bong bóng, cùng cỡ với khung vẽ con thú.
pub struct Voice {
    size: (u32, u32),
    pixels: Vec<u8>,
    ink: Option<Ink>,
}

impl Voice {
    pub fn new(size: (u32, u32)) -> Self {
        Voice { size, pixels: vec![0; (size.0 * size.1 * 4) as usize], ink: None }
    }

    /// Tờ hình vừa viết: BGRA nhân sẵn độ trong suốt, dòng trên cùng trước.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Viết bong bóng lên tờ hình. `said` chạy từ 0 tới 1 trong lúc kêu, `scale` là số điểm ảnh trên mỗi đơn vị khung xương.
    pub fn draw(&mut self, scale: f32, cat: &Animator, chosen: Settings, said: f32) -> Result<()> {
        let Settings { pet, language, .. } = chosen;
        // Thú cỡ nhỏ thì chữ vẫn phải đọc được.
        let size = (16.0 * scale).max(11.0);
        let word = if cat.act() == Act::Pet { language.purr() } else { language.voice(pet.is_dog()) };
        if self.ink.as_ref().is_none_or(|i| i.word != word || i.font != language.font() || i.size != size) {
            self.ink = Some(unsafe { Ink::new(word, language.font(), size)? });
        }
        let ink = self.ink.as_ref().unwrap();
        let (width, height) = (self.size.0 as f32, self.size.1 as f32);

        // Bong bóng nằm phía lưng, chỗ trống cạnh tai, đuôi chỉ về phía đầu.
        let away = if cat.heading.cos() <= 0.0 { 1.0 } else { -1.0 };
        let (x, y) = rig::head(cat, pet);
        let (x, y) = (width / 2.0 + x * scale, height / 2.0 - y * scale);
        let line = (size * 0.1).max(1.0);
        let room = ink.room();
        let (w, h) = (room.0 + size * 1.05, room.1 + size * 0.2);
        let edge = line + 1.0;
        let left = (x + away * (15.0 * scale + w / 2.0) - w / 2.0).clamp(edge, (width - edge - w).max(edge));
        let top = (y - 27.0 * scale - h).max(edge);
        let (right, bottom) = (left + w, top + h);
        let tip = (if away > 0.0 { left + w * 0.16 } else { right - w * 0.16 }, bottom + size * 0.42);

        // Bật ra hơi quá đà rồi về đúng cỡ, đung đưa nhẹ, hết lời thì thu lại chỗ đầu đuôi.
        let open = smooth(0.0, 0.09, said) * smooth(1.0, 0.93, said);
        let pop = open * (1.0 + 0.1 * smooth(0.03, 0.09, said) * smooth(0.18, 0.09, said));
        let (s, c) = (away * (5.0 + 2.5 * (said * 14.0).sin()).to_radians()).sin_cos();

        self.pixels.fill(0);
        if pop < 0.01 {
            return Ok(());
        }
        let middle = ((left + right) / 2.0, (top + bottom) / 2.0);
        let root = |k: f32| (tip.0 + away * size * k, bottom - line);
        let tail = [root(0.12), tip, root(0.72)];
        let start = (middle.0 - room.0 / 2.0, middle.1 - room.1 / 2.0);
        // Từ điểm ảnh trên hình ngược về chỗ của nó khi bong bóng chưa nghiêng, chưa thu.
        let back = |x: f32, y: f32| {
            let (x, y) = ((x - tip.0) / pop, (y - tip.1) / pop);
            (tip.0 + x * c + y * s, tip.1 - x * s + y * c)
        };
        for (n, out) in self.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (px, py) = ((n as u32 % self.size.0) as f32, (n as u32 / self.size.0) as f32);
            let p = back(px + 0.5, py + 0.5);
            let far = slab((p.0 - middle.0, p.1 - middle.1), (w / 2.0, h / 2.0), h * 0.48).min(wedge(p, tail));
            let cover = |d: f32| (0.5 - d * pop).clamp(0.0, 1.0);
            let whole = cover(far - line);
            if whole == 0.0 {
                continue;
            }
            // Chữ: trung bình 16 chỗ trong điểm ảnh.
            let text = if far < 0.0 {
                (0..16).map(|k| back(px + ((k % 4) as f32 + 0.5) / 4.0, py + ((k / 4) as f32 + 0.5) / 4.0)).map(|q| ink.at(q.0 - start.0, q.1 - start.1)).sum::<f32>() / 16.0
            } else {
                0.0
            };
            let paper = cover(far) * (1.0 - text);
            for k in 0..3 {
                let color = INK[k] * (whole - paper) + PAPER[k] * paper;
                out[2 - k] = (color * 255.0).round() as u8;
            }
            out[3] = (whole * 255.0).round() as u8;
        }
        Ok(())
    }
}
