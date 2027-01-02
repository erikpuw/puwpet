#![windows_subsystem = "windows"]
//! Mèo Xiêm chạy theo chuột trên desktop.
use puwpet::follow::{Follower, Mouse};
use puwpet::pose::Act;
use puwpet::stage::Stage;
use puwpet::words::Text;
use puwpet::dot::{self, Look};
use puwpet::settings;
use puwpet::{fullscreen, panel};
use std::cell::RefCell;
use std::time::{Duration, Instant};
use windows::core::{s, w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const TRAY: u32 = WM_APP + 1;
/// Mở lại ứng dụng khi mèo đang chạy thì hiện cài đặt.
const OPEN_SETTINGS: u32 = WM_APP + 2;
const MENU_SETTINGS: usize = 3;
const MENU_QUIT: usize = 2;

/// Việc chuột đã làm, gom lại giữa hai khung hình.
#[derive(Default)]
struct Input {
    left: u32,
    right: u32,
    middle: u32,
    wheel: f32,
    /// Chuột vừa động đậy, cần vẽ ngay.
    stirred: bool,
    /// Windows vừa nạp lại bộ con trỏ.
    cursors_reset: bool,
    taskbar: u32,
    icon: HICON,
}

thread_local! {
    static INPUT: RefCell<Input> = RefCell::default();
}

fn main() {
    if let Err(error) = run() {
        let text = HSTRING::from(format!("puwpet không chạy được.\n{}", error.message()));
        unsafe { MessageBoxW(None, &text, w!("puwpet"), MB_ICONERROR) };
    }
}

struct InstanceLock(HANDLE);

impl Drop for InstanceLock {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

unsafe fn acquire_instance_lock(name: PCWSTR) -> Result<Option<InstanceLock>> {
    match CreateMutexW(None, true, name) {
        Ok(handle) => {
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                return Ok(None);
            }
            Ok(Some(InstanceLock(handle)))
        }
        Err(err) if err.code() == ERROR_ACCESS_DENIED.to_hresult() => Ok(None),
        Err(err) => Err(err),
    }
}

fn run() -> Result<()> {
    unsafe {
        // Chỉ cho một con mèo chạy (kể cả khác quyền Admin / Thường).
        let Some(_only) = acquire_instance_lock(w!("Local\\puwpet"))? else {
            if let Ok(running) = FindWindowW(w!("puwpet"), w!("puwpet")) {
                let mut process = 0;
                GetWindowThreadProcessId(running, Some(&mut process));
                let _ = AllowSetForegroundWindow(process);
                let _ = PostMessageW(Some(running), OPEN_SETTINGS, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        };
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
        run_at_full_speed();
        settings::load();
        // Lỗi giữa chừng cũng phải trả con trỏ lại.
        let report = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            dot::restore();
            report(info);
        }));
        let mut dot = dot::Dot::default();
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: instance, lpszClassName: w!("puwpet"), ..Default::default() };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("puwpet"),
            w!("puwpet"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(instance),
            None,
        )?;
        // Thiếu dòng này thì cửa sổ cho bấm xuyên qua không hiện hình.
        SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA)?;
        stay_out_of_glass(window);
        listen_to_mouse(Some(window))?;

        let mut pointer = POINT::default();
        GetCursorPos(&mut pointer)?;
        let mut scale = scale_at(pointer);
        let mut cat = Follower::new(pointer.x as f32, pointer.y as f32, scale);
        // Biểu tượng số 1 do build.rs gắn vào file chạy.
        let (small_x, small_y) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        let icon = HICON(LoadImageW(Some(instance), PCWSTR(1 as _), IMAGE_ICON, small_x, small_y, LR_DEFAULTCOLOR)?.0);
        INPUT.with_borrow_mut(|i| {
            i.icon = icon;
            i.taskbar = RegisterWindowMessageW(w!("TaskbarCreated"));
        });
        // Bản đã ký chạy ở lớp trên cả menu Start; ở đó Windows chặn tin nhắn từ chương trình thường nên phải xin nhận.
        for message in [INPUT.with_borrow(|i| i.taskbar), WM_SETTINGCHANGE, OPEN_SETTINGS] {
            let _ = ChangeWindowMessageFilterEx(window, message, MSGFLT_ALLOW, None);
        }
        add_tray(window, icon);

        let mut stage = Stage::new(window, scale)?;
        stage.show(&cat, settings::current(), None)?;
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);

        let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)?;
        let (mut last, mut next) = (Instant::now(), Instant::now());
        let mut next_housekeep = Instant::now();
        let mut away = false;
        let mut was_asleep = false;
        // Lần chạm máy gần nhất, và từ đó tới nay chuột có động đậy không.
        let (mut touched, mut by_mouse) = (last_input(), false);
        loop {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                if message.message == WM_QUIT {
                    remove_tray(window);
                    let _ = DestroyIcon(icon);
                    // Trả con trỏ gốc rồi thoát luôn: lần đầu chạy, dọn card phải chờ nó dịch xong mã vẽ, có khi cả chục giây.
                    drop(dot);
                    std::process::exit(0);
                }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            let stirred = INPUT.with_borrow_mut(|i| std::mem::take(&mut i.stirred));
            by_mouse |= stirred;
            let now = Instant::now();
            if stirred {
                next = next.min(last + Duration::from_micros(16_600));
            }
            if now < next {
                let due = -((next - now).as_nanos() as i64 / 100).max(1);
                SetWaitableTimer(timer, &due, 0, None, None, false)?;
                MsgWaitForMultipleObjects(Some(&[timer]), false, INFINITE, QS_ALLINPUT);
                continue;
            }
            // Nhường trọn màn hình và con trỏ cho game: trả con trỏ gốc một lần rồi không đụng tới nữa.
            let housekeep = now >= next_housekeep;
            if housekeep {
                next_housekeep = now + Duration::from_millis(250);
                if fullscreen::active() != away {
                    away = !away;
                    if away {
                        dot.set(Look::Arrow)?;
                        stage.trim();
                    }
                    listen_to_mouse((!away).then_some(window))?;
                    let _ = ShowWindow(window, if away { SW_HIDE } else { SW_SHOWNOACTIVATE });
                }
            }
            if away {
                next = now + Duration::from_millis(250);
                continue;
            }
            // Hộp xin quyền hay màn hình khóa đang hiện thì không đọc được chuột: trả con trỏ gốc, chờ rồi thử lại.
            let before = pointer;
            if GetCursorPos(&mut pointer).is_err() {
                dot.set(Look::Arrow)?;
                next = now + Duration::from_millis(250);
                continue;
            }
            if INPUT.with_borrow_mut(|i| std::mem::take(&mut i.cursors_reset)) {
                dot.forget();
            }
            let fresh = scale_at(pointer);
            if fresh != scale {
                scale = fresh;
                cat.scale = scale;
                stage.resize(scale)?;
            }
            let chosen = settings::current();
            cat.anim.dog = chosen.pet.is_dog();
            let mut state = INPUT.with_borrow_mut(|i| read_mouse(i, pointer));
            // Có người chạm máy mà không phải chuột thì là gõ phím, trừ lúc giữ Ctrl để vuốt.
            by_mouse |= pointer != before || state.any_down;
            state.typed = std::mem::replace(&mut touched, last_input()) != touched && !std::mem::take(&mut by_mouse) && !state.ctrl;
            let mut elapsed = (now - last).as_secs_f32().clamp(0.001, 0.25);
            last = now;
            // Chia nhỏ quãng nghỉ dài; nút bấm và con lăn chỉ tính một lần.
            while elapsed > 0.0 {
                let dt = elapsed.min(0.05);
                cat.step(dt, state);
                elapsed -= dt;
                state = Mouse { left_clicks: 0, right_clicks: 0, middle_clicks: 0, scroll: 0.0, typed: false, ..state };
            }
            // Bàn chân phải đè lên chấm, mà con trỏ luôn nằm trên cùng: lúc đó giấu con trỏ và tự vẽ chấm bên dưới.
            let under_paw = if chosen.dot && cat.anim.pressing() && over_arrow() {
                stage.dot_at(&cat, pointer, chosen.size.scale())
            } else {
                None
            };
            if under_paw.is_none() {
                dot.set(if chosen.dot { Look::Dot } else { Look::Arrow })?;
            }
            let shown = match stage.show(&cat, chosen, under_paw) {
                Ok(shown) => shown,
                // Card vừa khởi động lại hoặc vừa cập nhật: dựng lại từ đầu.
                Err(_) => {
                    drop(stage);
                    stage = Stage::new(window, scale)?;
                    false
                }
            };
            if housekeep {
                stay_on_top(window);
            }
            // Chấm tự vẽ đã lên hình thì mới giấu con trỏ.
            if under_paw.is_some() && shown {
                dot.set(Look::UnderPaw)?;
            }
            // Càng nằm yên càng vẽ thưa cho nhẹ máy.
            let asleep = cat.asleep();
            if asleep && !was_asleep {
                stage.trim();
            }
            was_asleep = asleep;
            let pause = if asleep {
                50_000
            } else if cat.anim.act() == Act::Type || cat.resting() {
                33_300
            } else {
                16_600
            };
            next = now + Duration::from_micros(pause);
        }
    }
}

/// Windows hãm ứng dụng không có cửa sổ đang dùng, làm hình về trễ cả trăm mili giây và con thú chạy giật.
/// Bản Windows cũ không có chế độ hãm này thì báo lỗi, bỏ qua được.
unsafe fn run_at_full_speed() {
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: 0,
    };
    let _ = SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, (&raw const state).cast(), size_of_val(&state) as u32);
}

/// Lúc nào có người chạm máy lần cuối. Windows chỉ cho biết thời điểm, không cho biết phím nào.
unsafe fn last_input() -> u32 {
    let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
    let _ = GetLastInputInfo(&mut last);
    last.dwTime
}

/// Lớp kính của puwbar và puw-notch chụp màn hình phía sau (Desktop Duplication) rồi vẽ lại, nên con thú đứng trên kính sẽ hiện thêm bóng trong kính.
/// Cờ này chỉ ẩn con thú khỏi kiểu chụp đó. Hàm không có trong tài liệu của Windows; Windows từ chối thì con thú vẫn chạy như cũ.
unsafe fn stay_out_of_glass(window: HWND) {
    const WCA_EXCLUDED_FROM_DDA: u32 = 24;
    #[repr(C)]
    struct Attribute {
        kind: u32,
        value: *mut i32,
        size: usize,
    }
    type Set = unsafe extern "system" fn(HWND, *mut Attribute) -> i32;
    let Some(set) = GetModuleHandleW(w!("user32.dll")).ok().and_then(|user| GetProcAddress(user, s!("SetWindowCompositionAttribute"))) else {
        return;
    };
    let set: Set = std::mem::transmute(set);
    let mut on = 1;
    set(window, &mut Attribute { kind: WCA_EXCLUDED_FROM_DDA, value: &mut on, size: size_of::<i32>() });
}

/// Nghe con lăn và nút bấm dù chuột đang ở ứng dụng khác; `None` thì thôi nghe.
unsafe fn listen_to_mouse(window: Option<HWND>) -> Result<()> {
    let flags = if window.is_some() { RIDEV_INPUTSINK } else { RIDEV_REMOVE };
    let mouse = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: flags, hwndTarget: window.unwrap_or_default() };
    RegisterRawInputDevices(&[mouse], size_of::<RAWINPUTDEVICE>() as u32)
}

unsafe fn scale_at(point: POINT) -> f32 {
    let (mut x, mut y) = (96, 96);
    let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
    let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
    settings::current().size.scale() * x as f32 / 96.0
}

/// Bỏ qua tooltip, bóng đổ và menu bật tạm để khỏi tranh Z-order làm chúng chớp liên tục.
fn is_transient_popup(name: &[u16]) -> bool {
    const IGNORED: [&str; 4] = ["tooltips_class32", "SysShadow", "#32768", "Xaml_WindowedPopupClass"];
    IGNORED.iter().any(|target| {
        name.len() == target.len() && name.iter().zip(target.bytes()).all(|(&u, b)| u < 128 && (u as u8).eq_ignore_ascii_case(&b))
    })
}

/// Cửa sổ nào mở sau hay tự nâng lên mà đè con thú thì đưa con thú trở lại trên cùng.
/// Menu Start và các bảng của Windows ở lớp cao hơn, chỉ bản đã ký mới lên trên được.
unsafe fn stay_on_top(window: HWND) {
    let (mut pet, mut place, mut shared) = (RECT::default(), RECT::default(), RECT::default());
    let mut name = [0u16; 64];
    let _ = GetWindowRect(window, &mut pet);
    let mut above = GetWindow(window, GW_HWNDPREV);
    while let Ok(other) = above {
        if IsWindowVisible(other).as_bool() && GetWindowRect(other, &mut place).is_ok() && IntersectRect(&mut shared, &place, &pet).as_bool() {
            let len = GetClassNameW(other, &mut name) as usize;
            if !is_transient_popup(&name[..len]) {
                let _ = SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                return;
            }
        }
        above = GetWindow(other, GW_HWNDPREV);
    }
}

/// Chuột đang là mũi tên, không phải bàn tay hay chữ I.
unsafe fn over_arrow() -> bool {
    let mut cursor = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    GetCursorInfo(&mut cursor).is_ok() && cursor.flags == CURSOR_SHOWING && LoadCursorW(None, IDC_ARROW).is_ok_and(|c| c == cursor.hCursor)
}

unsafe fn read_mouse(input: &mut Input, at: POINT) -> Mouse {
    // Windows có thể báo vừa bấm trước khi báo đang giữ, nên vừa bấm cũng tính là đang giữ.
    let down = |key: VIRTUAL_KEY, clicks: u32| clicks > 0 || GetAsyncKeyState(key.0 as i32) < 0;
    let left_down = down(VK_LBUTTON, input.left);
    let mut cursor = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    let busy = GetCursorInfo(&mut cursor).is_ok()
        && [IDC_WAIT, IDC_APPSTARTING].iter().any(|id| LoadCursorW(None, *id).is_ok_and(|c| c == cursor.hCursor));
    let state = Mouse {
        x: at.x as f32,
        y: at.y as f32,
        left_clicks: input.left,
        right_clicks: input.right,
        middle_clicks: input.middle,
        left_down,
        any_down: left_down || down(VK_RBUTTON, input.right) || down(VK_MBUTTON, input.middle),
        scroll: input.wheel,
        busy,
        typed: false,
        ctrl: GetAsyncKeyState(VK_CONTROL.0 as i32) < 0,
    };
    (input.left, input.right, input.middle, input.wheel) = (0, 0, 0, 0.0);
    state
}

fn tray(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, ..Default::default() }
}

unsafe fn add_tray(window: HWND, icon: HICON) {
    let mut data = tray(window);
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.uCallbackMessage = TRAY;
    data.hIcon = icon;
    for (to, from) in data.szTip.iter_mut().zip("puwpet".encode_utf16()) {
        *to = from;
    }
    let _ = Shell_NotifyIconW(NIM_ADD, &data);
}

unsafe fn remove_tray(window: HWND) {
    let _ = Shell_NotifyIconW(NIM_DELETE, &tray(window));
}

unsafe fn show_menu(window: HWND) -> Result<()> {
    let language = settings::current().language;
    let menu = CreatePopupMenu()?;
    AppendMenuW(menu, MF_STRING, MENU_SETTINGS, &HSTRING::from(language.text(Text::Settings)))?;
    AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
    AppendMenuW(menu, MF_STRING, MENU_QUIT, &HSTRING::from(language.text(Text::Quit)))?;
    let mut at = POINT::default();
    GetCursorPos(&mut at)?;
    // Cần nhận tiêu điểm thì bấm ra ngoài menu mới tự đóng.
    let _ = SetForegroundWindow(window);
    // Menu chặn vòng lặp chính, mà bấm chuột phải lại vừa giấu con trỏ dưới bàn chân: trả mũi tên gốc cho tới khi menu đóng.
    dot::restore();
    let _ = TrackPopupMenu(menu, TPM_RIGHTBUTTON, at.x, at.y, None, window, None);
    INPUT.with_borrow_mut(|i| i.cursors_reset = true);
    DestroyMenu(menu)
}

extern "system" fn window_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match message {
            WM_INPUT => {
                read_raw(HRAWINPUT(lparam.0 as *mut _));
                DefWindowProcW(window, message, wparam, lparam)
            }
            OPEN_SETTINGS => {
                panel::open(window);
                LRESULT(0)
            }
            TRAY if lparam.0 as u32 == WM_LBUTTONUP => {
                panel::open(window);
                LRESULT(0)
            }
            TRAY if lparam.0 as u32 == WM_RBUTTONUP => {
                let _ = show_menu(window);
                LRESULT(0)
            }
            WM_COMMAND => {
                match wparam.0 & 0xffff {
                    MENU_SETTINGS => panel::open(window),
                    MENU_QUIT => PostQuitMessage(0),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE if wparam.0 == SPI_SETCURSORS.0 as usize => {
                INPUT.with_borrow_mut(|i| i.cursors_reset = true);
                LRESULT(0)
            }
            WM_CLOSE | WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => {
                // Explorer khởi động lại thì gắn lại biểu tượng khay.
                let (taskbar, icon) = INPUT.with_borrow(|i| (i.taskbar, i.icon));
                if taskbar != 0 && message == taskbar {
                    add_tray(window, icon);
                }
                DefWindowProcW(window, message, wparam, lparam)
            }
        }
    }
}

unsafe fn read_raw(handle: HRAWINPUT) {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    let read = GetRawInputData(handle, RID_INPUT, Some((&raw mut raw).cast()), &mut size, size_of::<RAWINPUTHEADER>() as u32);
    if read == u32::MAX || read == 0 || raw.header.dwType != RIM_TYPEMOUSE.0 {
        return;
    }
    let buttons = raw.data.mouse.Anonymous.Anonymous;
    let flags = buttons.usButtonFlags as u32;
    INPUT.with_borrow_mut(|i| {
        i.stirred = true;
        i.left += (flags & RI_MOUSE_LEFT_BUTTON_DOWN != 0) as u32;
        i.right += (flags & RI_MOUSE_RIGHT_BUTTON_DOWN != 0) as u32;
        i.middle += (flags & RI_MOUSE_MIDDLE_BUTTON_DOWN != 0) as u32;
        if flags & RI_MOUSE_WHEEL != 0 {
            i.wheel += buttons.usButtonData as i16 as f32 / WHEEL_DELTA as f32;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_lock_blocks_second_acquire_until_dropped() {
        let name = HSTRING::from(format!("Local\\puwpet.LockTest.{}", std::process::id()));
        unsafe {
            let first = acquire_instance_lock(PCWSTR(name.as_ptr()))
                .expect("first lock should not fail")
                .expect("first lock should acquire");
            assert!(
                acquire_instance_lock(PCWSTR(name.as_ptr()))
                    .expect("second lock should not fail")
                    .is_none()
            );
            drop(first);
            let third = acquire_instance_lock(PCWSTR(name.as_ptr()))
                .expect("third lock should not fail")
                .expect("third lock should acquire after release");
            drop(third);
        }
    }
}
