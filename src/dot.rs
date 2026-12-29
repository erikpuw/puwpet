//! Đổi mũi tên chuột của Windows thành dấu chấm, và trả lại như cũ.
use windows::core::{Owned, Result};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Bán kính chấm đen và bề dày viền trắng ở màn hình 100%.
pub const RADIUS: f32 = 3.0;
pub const RIM: f32 = 1.5;

/// Mũi tên đang trông thế nào.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Look {
    #[default]
    Arrow,
    Dot,
    /// Chấm được vẽ cùng con thú để bàn chân đè lên được.
    UnderPaw,
}

/// Giữ trạng thái con trỏ. Bỏ đi thì con trỏ cũ trở lại.
#[derive(Default)]
pub struct Dot {
    shown: Look,
}

impl Dot {
    pub fn set(&mut self, look: Look) -> Result<()> {
        if look != self.shown {
            // Ghi trước để lỗi thì báo một lần, không thử lại mỗi khung hình.
            self.shown = look;
            match look {
                Look::Arrow => restore(),
                Look::Dot => show(pixels)?,
                Look::UnderPaw => show(|size, _| vec![0; (size * size) as usize])?,
            }
        }
        Ok(())
    }

    /// Windows vừa nạp lại bộ con trỏ nên phải đặt lại.
    pub fn forget(&mut self) {
        self.shown = Look::Arrow;
    }
}

impl Drop for Dot {
    fn drop(&mut self) {
        if self.shown != Look::Arrow {
            restore();
        }
    }
}

/// Nạp lại đúng bộ con trỏ người dùng đã chọn trong Windows.
pub fn restore() {
    let _ = unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
}

fn show(draw: impl Fn(i32, f32) -> Vec<u32>) -> Result<()> {
    unsafe {
        let dpi = GetDpiForSystem();
        let size = GetSystemMetricsForDpi(SM_CXCURSOR, dpi);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let color = Owned::new(CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?);
        let argb = draw(size, dpi as f32 / 96.0);
        std::slice::from_raw_parts_mut(bits.cast::<u32>(), (size * size) as usize).copy_from_slice(&argb);
        // Windows dựa vào mặt nạ 1-bit để đo cỡ con trỏ khi đặt tooltip; nếu để toàn 0xFF thì tooltip đè ngay lên hotspot gây chớp.
        let mask_bits = and_mask(size, &argb);
        let mask = Owned::new(CreateBitmap(size, size, 1, 1, Some(mask_bits.as_ptr().cast())));
        let middle = size as u32 / 2;
        let cursor = CreateIconIndirect(&ICONINFO { fIcon: false.into(), xHotspot: middle, yHotspot: middle, hbmMask: *mask, hbmColor: *color })?;
        // Windows giữ và tự hủy con trỏ này. Các hình khác như bàn tay, chữ I để nguyên.
        SetSystemCursor(HCURSOR(cursor.0), OCR_NORMAL)
    }
}

/// Tạo mặt nạ AND 1-bit chuẩn hàng 2-byte từ ảnh ARGB: bit 0 là đục, bit 1 là trong suốt.
fn and_mask(size: i32, argb: &[u32]) -> Vec<u8> {
    let row = ((size + 15) / 16 * 2) as usize;
    let mut mask = vec![0xFFu8; row * size as usize];
    for y in 0..size as usize {
        for x in 0..size as usize {
            if (argb[y * size as usize + x] >> 24) >= 128 {
                mask[y * row + x / 8] &= !(0x80 >> (x & 7));
            }
        }
    }
    mask
}

/// Chấm đen viền trắng, mép mềm; mỗi điểm là 0xAARRGGBB.
fn pixels(size: i32, scale: f32) -> Vec<u32> {
    let middle = (size / 2) as f32 + 0.5;
    let at = |i: i32| {
        let (x, y) = ((i % size) as f32 + 0.5 - middle, (i / size) as f32 + 0.5 - middle);
        let inside = |radius: f32| (radius * scale + 0.5 - x.hypot(y)).clamp(0.0, 1.0);
        let white = ((1.0 - inside(RADIUS)) * 255.0).round() as u32;
        (((inside(RADIUS + RIM) * 255.0).round() as u32) << 24) | (white * 0x010101)
    };
    (0..size * size).map(at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cham_den_vien_trang_nen_trong_suot() {
        for (size, scale) in [(32, 1.0), (48, 1.5), (64, 2.0)] {
            let dot = pixels(size, scale);
            let at = |x: i32| dot[(size / 2 * size + x) as usize];
            assert_eq!(at(size / 2), 0xFF000000, "giữa đen đặc");
            assert_eq!(at(size / 2 + (4.0 * scale).round() as i32) & 0xFFFFFF, 0xFFFFFF, "viền trắng");
            assert_eq!(at(0) >> 24, 0, "ngoài trong suốt");
        }
    }

    #[test]
    fn mat_na_con_tro_khop_diem_cham_va_trong_suot_khi_rong() {
        let size = 32;
        let row = ((size + 15) / 16 * 2) as usize;
        let bit = |mask: &[u8], x: usize, y: usize| (mask[y * row + x / 8] >> (7 - (x & 7))) & 1;

        let dot = pixels(size, 1.0);
        let mask = and_mask(size, &dot);
        assert_eq!(bit(&mask, 16, 16), 0, "tâm chấm phải đục trong mặt nạ");
        assert_eq!(bit(&mask, 16, 19), 0, "viền dưới chấm phải đục để Windows đo đúng chiều cao");
        assert_eq!(bit(&mask, 0, 0), 1, "góc ngoài phải trong suốt");

        let empty = vec![0u32; (size * size) as usize];
        assert!(and_mask(size, &empty).into_iter().all(|b| b == 0xFF), "con trỏ tàng hình phải để toàn 0xFF");
    }
}
