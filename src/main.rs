#![windows_subsystem = "windows"]
//! Mèo Xiêm chạy theo chuột trên desktop.
use puwpet::follow::{Follower, Mouse};
use puwpet::pose::Act;
use puwpet::render::Renderer;
use puwpet::rig::{feet_below_center, VIEW};
use puwpet::voice::Voice;
use puwpet::words::Text;
use puwpet::dot::{self, Look};
use puwpet::settings::{self, Settings};
use puwpet::{fullscreen, panel};
use std::cell::RefCell;
use std::time::{Duration, Instant};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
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

fn run() -> Result<()> {
    unsafe {
        // Chỉ cho một con mèo chạy.
        let _only = CreateMutexW(None, true, w!("Local\\puwpet"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(running) = FindWindowW(w!("puwpet"), w!("puwpet")) {
                let mut process = 0;
                GetWindowThreadProcessId(running, Some(&mut process));
                let _ = AllowSetForegroundWindow(process);
                PostMessageW(Some(running), OPEN_SETTINGS, WPARAM(0), LPARAM(0))?;
            }
            return Ok(());
        }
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
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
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
        listen_to_mouse(Some(window))?;

        let mut pointer = POINT::default();
        GetCursorPos(&mut pointer)?;
        let mut scale = scale_at(pointer);
        let mut cat = Follower::new(pointer.x as f32, pointer.y as f32, scale);
        let mut renderer = Renderer::new()?;
        // Biểu tượng số 1 do build.rs gắn vào file chạy.
        let (small_x, small_y) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        let icon = HICON(LoadImageW(Some(instance), PCWSTR(1 as _), IMAGE_ICON, small_x, small_y, LR_DEFAULTCOLOR)?.0);
        INPUT.with_borrow_mut(|i| {
            i.icon = icon;
            i.taskbar = RegisterWindowMessageW(w!("TaskbarCreated"));
        });
        // Bản đã ký chạy ở lớp trên cả menu Start; ở đó Windows chặn tin nhắn từ chương trình thường nên phải xin nhận.
        for message in [INPUT.with_borrow(|i| i.taskbar), WM_SETTINGCHANGE] {
            let _ = ChangeWindowMessageFilterEx(window, message, MSGFLT_ALLOW, None);
        }
        add_tray(window, icon);

        let mut surface = Surface::new(scale)?;
        surface.show(window, &mut renderer, &cat, settings::current())?;
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);

        let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)?;
        let (mut last, mut next) = (Instant::now(), Instant::now());
        let mut away = false;
        loop {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                if message.message == WM_QUIT {
                    remove_tray(window);
                    let _ = DestroyIcon(icon);
                    return Ok(());
                }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            let stirred = INPUT.with_borrow_mut(|i| std::mem::take(&mut i.stirred));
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
            if fullscreen::active() != away {
                away = !away;
                if away {
                    dot.set(Look::Arrow)?;
                }
                listen_to_mouse((!away).then_some(window))?;
                let _ = ShowWindow(window, if away { SW_HIDE } else { SW_SHOWNOACTIVATE });
            }
            if away {
                next = now + Duration::from_millis(250);
                continue;
            }
            // Hộp xin quyền hay màn hình khóa đang hiện thì không đọc được chuột: trả con trỏ gốc, chờ rồi thử lại.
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
                surface = Surface::new(scale)?;
            }
            let chosen = settings::current();
            cat.anim.dog = chosen.pet.is_dog();
            let state = INPUT.with_borrow_mut(|i| read_mouse(i, pointer));
            let mut elapsed = (now - last).as_secs_f32().clamp(0.001, 0.25);
            last = now;
            // Chia nhỏ quãng nghỉ dài; nút bấm và con lăn chỉ tính một lần.
            let mut state = state;
            while elapsed > 0.0 {
                let dt = elapsed.min(0.05);
                cat.step(dt, state);
                elapsed -= dt;
                state = Mouse { left_clicks: 0, right_clicks: 0, middle_clicks: 0, scroll: 0.0, ..state };
            }
            // Bàn chân phải đè lên chấm, mà con trỏ luôn nằm trên cùng: lúc đó giấu con trỏ và tự vẽ chấm bên dưới.
            let under_paw = if chosen.dot && cat.anim.pressing() && over_arrow() {
                surface.dot_at(&cat, pointer, chosen.size.scale())
            } else {
                None
            };
            renderer.dot = under_paw.unwrap_or_default();
            if under_paw.is_none() {
                dot.set(if chosen.dot { Look::Dot } else { Look::Arrow })?;
            }
            surface.show(window, &mut renderer, &cat, chosen)?;
            stay_on_top(window);
            if under_paw.is_some() {
                dot.set(Look::UnderPaw)?;
            }
            // Càng nằm yên càng vẽ thưa cho nhẹ máy.
            let pause = if cat.asleep() {
                100_000
            } else if cat.resting() {
                // Đuôi đang lắc thì vẽ dày hơn cho mượt.
                if cat.anim.dog || cat.anim.act() == Act::Idle { 33_300 } else { 50_000 }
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

/// Cửa sổ nào mở sau hay tự nâng lên mà đè con thú thì đưa con thú trở lại trên cùng.
/// Menu Start và các bảng của Windows ở lớp cao hơn, chỉ bản đã ký mới lên trên được.
unsafe fn stay_on_top(window: HWND) {
    let (mut pet, mut place, mut shared) = (RECT::default(), RECT::default(), RECT::default());
    let _ = GetWindowRect(window, &mut pet);
    let mut above = GetWindow(window, GW_HWNDPREV);
    while let Ok(other) = above {
        if IsWindowVisible(other).as_bool() && GetWindowRect(other, &mut place).is_ok() && IntersectRect(&mut shared, &place, &pet).as_bool() {
            let _ = SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            return;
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
    };
    (input.left, input.right, input.middle, input.wheel) = (0, 0, 0, 0.0);
    state
}

/// Ảnh trong suốt đưa thẳng lên màn hình.
struct Surface {
    width: u32,
    height: u32,
    scale: f32,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    pixels: *mut u8,
    /// Chỉ tạo khi con thú kêu lần đầu.
    voice: Option<Voice>,
}

impl Surface {
    unsafe fn new(scale: f32) -> Result<Self> {
        let (width, height) = ((VIEW.0 * scale).round() as u32, (VIEW.1 * scale).round() as u32);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = std::ptr::null_mut();
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut pixels, None, 0)?;
        let dc = CreateCompatibleDC(None);
        let old = SelectObject(dc, bitmap.into());
        Ok(Surface { width, height, scale, dc, bitmap, old, pixels: pixels.cast(), voice: None })
    }

    /// Góc trên bên trái của khung vẽ trên màn hình.
    fn place(&self, cat: &Follower) -> POINT {
        POINT {
            x: (cat.x - self.width as f32 / 2.0).round() as i32,
            y: (cat.y - self.height as f32 / 2.0 - feet_below_center() * self.scale).round() as i32,
        }
    }

    /// Dấu chấm ở đúng chỗ chuột, cùng cỡ với con trỏ thật. Con thú chưa chạy tới, chấm lọt ngoài khung thì không có.
    fn dot_at(&self, cat: &Follower, pointer: POINT, size: f32) -> Option<[f32; 4]> {
        let place = self.place(cat);
        let x = (pointer.x - place.x) as f32 + 0.5 - self.width as f32 / 2.0;
        let y = self.height as f32 / 2.0 - (pointer.y - place.y) as f32 - 0.5;
        let edge = (dot::RADIUS + dot::RIM) / size * self.scale + 1.0;
        let inside = x.abs() + edge < self.width as f32 / 2.0 && y.abs() + edge < self.height as f32 / 2.0;
        inside.then_some([x / self.scale, y / self.scale, dot::RADIUS / size, dot::RIM / size])
    }

    unsafe fn show(&mut self, window: HWND, renderer: &mut Renderer, cat: &Follower, chosen: Settings) -> Result<()> {
        let out = std::slice::from_raw_parts_mut(self.pixels, (self.width * self.height * 4) as usize);
        renderer.draw(&cat.anim, chosen.pet, self.width, self.height, chosen.flat, out)?;
        if let Some(said) = cat.anim.voice() {
            if self.voice.is_none() {
                self.voice = Some(Voice::new()?);
            }
            let voice = self.voice.as_ref().unwrap();
            voice.draw(self.dc, (self.width, self.height), self.scale, &cat.anim, chosen, said)?;
        }
        let place = self.place(cat);
        let size = SIZE { cx: self.width as i32, cy: self.height as i32 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        // Lỗi thoáng qua khi màn hình khóa; khung sau sẽ vẽ lại.
        let _ = UpdateLayeredWindow(window, None, Some(&place), Some(&size), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
        Ok(())
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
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
                panel::open();
                LRESULT(0)
            }
            TRAY if lparam.0 as u32 == WM_LBUTTONUP => {
                panel::open();
                LRESULT(0)
            }
            TRAY if lparam.0 as u32 == WM_RBUTTONUP => {
                let _ = show_menu(window);
                LRESULT(0)
            }
            WM_COMMAND => {
                match wparam.0 & 0xffff {
                    MENU_SETTINGS => panel::open(),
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
