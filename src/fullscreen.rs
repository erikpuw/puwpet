//! Nhận biết game, phim hay trình chiếu đang chiếm trọn màn hình.
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Nền desktop và các lớp phủ của Windows cũng rộng bằng màn hình nhưng không phải ứng dụng.
const SHELL: [&str; 6] = ["Progman", "WorkerW", "Shell_TrayWnd", "XamlExplorerHostIslandWindow", "ForegroundStaging", "Windows.UI.Core.CoreWindow"];

/// Cửa sổ đang dùng phủ đúng kín một màn hình. Cửa sổ phóng to thường chừa taskbar hoặc tràn mép nên không tính.
pub fn active() -> bool {
    unsafe {
        let window = GetForegroundWindow();
        let mut place = RECT::default();
        if window.is_invalid() || !IsWindowVisible(window).as_bool() || GetWindowRect(window, &mut place).is_err() {
            return false;
        }
        let mut monitor = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut monitor).as_bool() || !same_place(place, monitor.rcMonitor) {
            return false;
        }
        let style = WINDOW_EX_STYLE(GetWindowLongW(window, GWL_EXSTYLE) as u32);
        // Công cụ chụp màn hình và lớp phủ nhìn xuyên được cũng rộng kín màn hình.
        let see_through = style.contains(WS_EX_LAYERED) && GetLayeredWindowAttributes(window, None, None, None).is_err();
        let mut name = [0u16; 64];
        let length = GetClassNameW(window, &mut name) as usize;
        !see_through && !style.contains(WS_EX_TOOLWINDOW) && !SHELL.contains(&String::from_utf16_lossy(&name[..length]).as_str())
    }
}

/// Vài game lệch một điểm ảnh ở mép.
fn same_place(a: RECT, b: RECT) -> bool {
    [(a.left, b.left), (a.top, b.top), (a.right, b.right), (a.bottom, b.bottom)].iter().all(|(a, b)| (a - b).abs() <= 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_cua_so_phu_dung_kin_man_hinh_moi_tinh() {
        let screen = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        assert!(same_place(screen, screen));
        assert!(same_place(RECT { bottom: 1081, ..screen }, screen), "game lệch một điểm ảnh");
        assert!(!same_place(RECT { bottom: 1032, ..screen }, screen), "chừa taskbar");
        assert!(!same_place(RECT { left: -8, top: -8, right: 1928, bottom: 1088 }, screen), "phóng to khi taskbar tự ẩn");
    }
}
