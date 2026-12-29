//! Cửa sổ cài đặt. Chạy ở luồng riêng nên mèo vẫn chạy khi cửa sổ đang mở.
use crate::follow::REST_LEFT;
use crate::pet::Pet;
use crate::pose::{Act, Animator};
use crate::render::Renderer;
use crate::rig::VIEW;
use crate::settings::{self, Settings, Size};
use crate::words::{Language, Text};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;

// Bố cục theo điểm ảnh ở màn hình 100%.
const WIDTH: i32 = 560;
const HEIGHT: i32 = 684;
const LEFT: i32 = 24;
const COLUMN: i32 = 176;
const CARD: (i32, i32) = (160, 132);
const PICTURE: (i32, i32) = (106, 100);

const PETS: i32 = 100;
const SIZES: i32 = 200;
const LANGUAGES: i32 = 300;
const AUTOSTART: i32 = 400;
const DOT: i32 = 401;
const FLAT: i32 = 402;
const GITHUB: i32 = 403;
const DONE: i32 = IDOK.0;

const PAPER: u32 = 0xFBF6EE;
const CARD_FILL: u32 = 0xFFFFFF;
const PRESSED: u32 = 0xF1E7D8;
const EDGE: u32 = 0xE0D2BF;
const INK: u32 = 0x3B2A23;
const BLUE: u32 = 0x1F66B5;
const BLUE_SOFT: u32 = 0xE6F1FC;
const OFF: u32 = 0x8A7A6D;
const FAINT: u32 = 0x75665A;

static OPENING: AtomicBool = AtomicBool::new(false);
static WINDOW: AtomicIsize = AtomicIsize::new(0);

/// Mở cửa sổ, hoặc đưa cửa sổ đang mở lên trước.
pub fn open() {
    if OPENING.swap(true, Ordering::SeqCst) {
        let window = HWND(WINDOW.load(Ordering::SeqCst) as *mut _);
        unsafe {
            if !window.is_invalid() {
                let _ = ShowWindow(window, SW_RESTORE);
                let _ = SetForegroundWindow(window);
            }
        }
        return;
    }
    std::thread::spawn(|| {
        if let Err(error) = unsafe { run() } {
            let text = HSTRING::from(error.message());
            unsafe { MessageBoxW(None, &text, w!("puwpet"), MB_ICONERROR) };
        }
        WINDOW.store(0, Ordering::SeqCst);
        OPENING.store(false, Ordering::SeqCst);
    });
}

struct Panel {
    scale: f32,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    write: IDWriteFactory,
    pictures: Vec<ID2D1Bitmap>,
    autostart: bool,
}

thread_local! {
    static PANEL: RefCell<Option<Panel>> = const { RefCell::new(None) };
}

unsafe fn run() -> Result<()> {
    let instance = HINSTANCE(GetModuleHandleW(None)?.0);
    let icon = LoadIconW(Some(instance), PCWSTR(1 as _)).unwrap_or_default();
    let class = WNDCLASSW {
        lpfnWndProc: Some(window_proc),
        hInstance: instance,
        hIcon: icon,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        lpszClassName: w!("puwpet-settings"),
        ..Default::default()
    };
    RegisterClassW(&class);

    let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
    let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE };
    // Tự nhân tỉ lệ màn hình nên giữ 96 để một đơn vị là một điểm ảnh.
    let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, ..Default::default() })?;
    let brush = target.CreateSolidColorBrush(&color(INK), None)?;
    let mut panel = Panel {
        scale: 1.0,
        target,
        brush,
        write: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
        pictures: vec![],
        autostart: settings::autostart(),
    };

    let window = CreateWindowExW(
        WS_EX_CONTROLPARENT,
        w!("puwpet-settings"),
        w!("puwpet"),
        WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        WIDTH,
        HEIGHT,
        None,
        None,
        Some(instance),
        None,
    )?;
    let ids = (0..6).map(|i| PETS + i).chain((0..3).map(|i| SIZES + i)).chain((0..6).map(|i| LANGUAGES + i)).chain([DOT, FLAT, AUTOSTART, GITHUB, DONE]);
    for id in ids {
        // Mỗi nhóm là một điểm dừng của phím Tab, phím mũi tên đi trong nhóm.
        let first = matches!(id, PETS | SIZES | LANGUAGES | DOT | FLAT | AUTOSTART | GITHUB | DONE);
        let style = WS_CHILD | WS_VISIBLE | if first { WS_GROUP | WS_TABSTOP } else { WINDOW_STYLE(0) } | WINDOW_STYLE(BS_OWNERDRAW as u32);
        CreateWindowExW(WS_EX_LEFT, w!("BUTTON"), None, style, 0, 0, 0, 0, Some(window), Some(HMENU(id as usize as *mut _)), Some(instance), None)?;
    }

    // Đặt giữa màn hình đang có chuột.
    let mut at = POINT::default();
    let _ = GetCursorPos(&mut at);
    let work = work_area(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST));
    SetWindowPos(window, None, work.left, work.top, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)?;
    panel.fit(window)?;
    let mut frame = RECT::default();
    GetWindowRect(window, &mut frame)?;
    let (x, y) = ((work.left + work.right - (frame.right - frame.left)) / 2, (work.top + work.bottom - (frame.bottom - frame.top)) / 2);
    SetWindowPos(window, None, x, y.max(work.top), 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)?;
    PANEL.with_borrow_mut(|p| *p = Some(panel));
    name_buttons(window);
    WINDOW.store(window.0 as isize, Ordering::SeqCst);
    let _ = ShowWindow(window, SW_SHOW);
    let _ = SetForegroundWindow(window);
    let _ = SetFocus(Some(GetDlgItem(Some(window), PETS + settings::current().pet as i32)?));

    let mut message = MSG::default();
    while GetMessageW(&mut message, None, 0, 0).as_bool() {
        if !IsDialogMessageW(window, &message).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    PANEL.with_borrow_mut(|p| *p = None);
    crate::render::clear_ram();
    Ok(())
}

unsafe fn work_area(monitor: HMONITOR) -> RECT {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let _ = GetMonitorInfoW(monitor, &mut info);
    info.rcWork
}

/// Vị trí từng nút.
fn place(id: i32) -> (i32, i32, i32, i32) {
    match id {
        DOT => (LEFT, 500, 336, 44),
        FLAT => (LEFT + 2 * COLUMN, 500, CARD.0, 44),
        AUTOSTART => (LEFT, 544, 336, 44),
        GITHUB => (LEFT + COLUMN, 620, CARD.0, 44),
        DONE => (LEFT + 2 * COLUMN, 620, CARD.0, 44),
        LANGUAGES.. => (LEFT + (id - LANGUAGES) * 86, 444, 82, 44),
        SIZES.. => (LEFT + (id - SIZES) * COLUMN, 364, CARD.0, 44),
        _ => (LEFT + (id - PETS) % 3 * COLUMN, 52 + (id - PETS) / 3 * (CARD.1 + 8), CARD.0, CARD.1),
    }
}

fn chosen(id: i32, s: Settings, autostart: bool) -> bool {
    id == PETS + s.pet as i32 || id == SIZES + s.size as i32 || id == LANGUAGES + s.language as i32 || (id == AUTOSTART && autostart) || (id == DOT && s.dot) || (id == FLAT && s.flat)
}

fn label(id: i32, language: Language) -> &'static str {
    match id {
        DOT => language.text(Text::Dot),
        FLAT => language.text(Text::Flat),
        AUTOSTART => language.text(Text::Autostart),
        GITHUB => "GitHub",
        DONE => language.text(Text::Done),
        LANGUAGES.. => Language::ALL[(id - LANGUAGES) as usize].name(),
        SIZES.. => language.size(Size::ALL[(id - SIZES) as usize]),
        _ => language.pet(Pet::ALL[(id - PETS) as usize]),
    }
}

/// Đặt tên cho tiêu đề và các nút, để trình đọc màn hình cũng đọc được.
unsafe fn name_buttons(window: HWND) {
    let language = settings::current().language;
    let _ = SetWindowTextW(window, &HSTRING::from(format!("puwpet - {}", language.text(Text::Settings))));
    let mut child = GetWindow(window, GW_CHILD);
    while let Ok(button) = child {
        let _ = SetWindowTextW(button, &HSTRING::from(label(GetDlgCtrlID(button), language)));
        child = GetWindow(button, GW_HWNDNEXT);
    }
}

fn color(hex: u32) -> D2D1_COLOR_F {
    let part = |shift: u32| (hex >> shift & 255) as f32 / 255.0;
    D2D1_COLOR_F { r: part(16), g: part(8), b: part(0), a: 1.0 }
}

struct Style {
    language: Language,
    size: f32,
    bold: bool,
    ink: u32,
    align: DWRITE_TEXT_ALIGNMENT,
}

impl Panel {
    /// Chọn tỉ lệ theo màn hình, thu lại nếu màn hình quá thấp, rồi xếp mọi thứ vào chỗ.
    unsafe fn fit(&mut self, window: HWND) -> Result<()> {
        let dpi = GetDpiForWindow(window);
        let style = WINDOW_STYLE(GetWindowLongW(window, GWL_STYLE) as u32);
        let mut frame = RECT::default();
        AdjustWindowRectExForDpi(&mut frame, style, false, WS_EX_CONTROLPARENT, dpi)?;
        let (extra_x, extra_y) = (frame.right - frame.left, frame.bottom - frame.top);
        let work = work_area(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST));
        self.scale = (dpi as f32 / 96.0).min((work.bottom - work.top - extra_y) as f32 / HEIGHT as f32);
        let k = |v: i32| (v as f32 * self.scale).round() as i32;
        SetWindowPos(window, None, 0, 0, k(WIDTH) + extra_x, k(HEIGHT) + extra_y, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE)?;
        let mut child = GetWindow(window, GW_CHILD);
        while let Ok(button) = child {
            let (x, y, w, h) = place(GetDlgCtrlID(button));
            SetWindowPos(button, None, k(x), k(y), k(w), k(h), SWP_NOZORDER | SWP_NOACTIVATE)?;
            child = GetWindow(button, GW_HWNDNEXT);
        }
        self.draw_pictures()?;
        let _ = InvalidateRect(Some(window), None, true);
        Ok(())
    }

    /// Vẽ sẵn hình xem trước của mọi con theo kiểu tô đang chọn, xong thì bỏ bộ vẽ tạm.
    unsafe fn draw_pictures(&mut self) -> Result<()> {
        let mut renderer = Renderer::new()?;
        let pictures = Pet::ALL.into_iter().map(|pet| self.picture(&mut renderer, pet)).collect::<Result<_>>()?;
        drop(renderer);
        crate::render::clear_ram();
        self.pictures = pictures;
        Ok(())
    }

    unsafe fn picture(&mut self, renderer: &mut Renderer, pet: Pet) -> Result<ID2D1Bitmap> {
        let mut cat = Animator::new(REST_LEFT);
        cat.dog = pet.is_dog();
        cat.play(Act::Idle, true);
        let zoom = self.scale * PICTURE.0 as f32 / VIEW.0;
        let (width, height) = ((VIEW.0 * zoom).round() as u32, (VIEW.1 * zoom).round() as u32);
        let mut pixels = vec![0; (width * height * 4) as usize];
        renderer.draw(&cat, pet, width, height, settings::current().flat, &mut pixels)?;
        let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
        let properties = D2D1_BITMAP_PROPERTIES { pixelFormat: format, dpiX: 96.0, dpiY: 96.0 };
        self.target.CreateBitmap(D2D_SIZE_U { width, height }, Some(pixels.as_ptr().cast()), width * 4, &properties)
    }

    unsafe fn begin(&self, dc: HDC, bounds: &RECT) -> Result<()> {
        self.target.BindDC(dc, bounds)?;
        self.target.BeginDraw();
        self.target.Clear(Some(&color(PAPER)));
        Ok(())
    }
    unsafe fn text(&self, text: &str, area: D2D_RECT_F, style: Style) -> Result<()> {
        let weight = if style.bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL };
        let format = self.write.CreateTextFormat(
            &HSTRING::from(style.language.font()),
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            style.size * self.scale,
            w!(""),
        )?;
        format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        format.SetTextAlignment(style.align)?;
        let text: Vec<u16> = text.encode_utf16().collect();
        self.target.DrawText(&text, &format, &area, self.brush(style.ink), D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL);
        Ok(())
    }
    unsafe fn brush(&self, hex: u32) -> &ID2D1SolidColorBrush {
        self.brush.SetColor(&color(hex));
        &self.brush
    }
    /// Hình bo góc, thụt vào `inset` để viền không bị cắt.
    fn round(&self, x: f32, y: f32, w: f32, h: f32, inset: f32, radius: f32) -> D2D1_ROUNDED_RECT {
        let k = self.scale;
        let rect = D2D_RECT_F { left: (x + inset) * k, top: (y + inset) * k, right: (x + w - inset) * k, bottom: (y + h - inset) * k };
        D2D1_ROUNDED_RECT { rect, radiusX: radius * k, radiusY: radius * k }
    }

    unsafe fn draw_window(&self, dc: HDC, bounds: &RECT) -> Result<()> {
        self.begin(dc, bounds)?;
        let language = settings::current().language;
        for (text, y, size) in [(Text::ChoosePet, 12, 18.0), (Text::Size, 336, 14.0), (Text::Language, 416, 14.0), (Text::About, 592, 14.0)] {
            let area = self.round(LEFT as f32, y as f32, 500.0, if size > 15.0 { 32.0 } else { 24.0 }, 0.0, 0.0).rect;
            self.text(language.text(text), area, Style { language, size, bold: true, ink: INK, align: DWRITE_TEXT_ALIGNMENT_LEADING })?;
        }
        for (text, y, size, ink) in [(concat!("puwpet v", env!("CARGO_PKG_VERSION")), 621.0, 14.0, INK), ("© 2026 erikpuw · MIT", 642.0, 12.0, FAINT)] {
            let area = self.round(LEFT as f32, y, CARD.0 as f32, 20.0, 0.0, 0.0).rect;
            self.text(text, area, Style { language, size, bold: false, ink, align: DWRITE_TEXT_ALIGNMENT_LEADING })?;
        }
        self.target.EndDraw(None, None)
    }

    unsafe fn draw_button(&self, item: &DRAWITEMSTRUCT) -> Result<()> {
        let id = item.CtlID as i32;
        let s = settings::current();
        let on = chosen(id, s, self.autostart);
        let switch = matches!(id, DOT | FLAT | AUTOSTART);
        let state = |flag: ODS_FLAGS| item.itemState.0 & flag.0 != 0;
        let pressed = state(ODS_SELECTED);
        let (_, _, w, h) = place(id);
        let (w, h) = (w as f32, h as f32);
        self.begin(item.hDC, &item.rcItem)?;
        let t = &self.target;
        let body = self.round(0.0, 0.0, w, h, 3.0, 10.0);
        let fill = match (id, on, pressed) {
            (DONE, ..) => if pressed { INK } else { BLUE },
            (_, _, true) => PRESSED,
            _ if switch => PAPER,
            (_, true, _) => BLUE_SOFT,
            _ => CARD_FILL,
        };
        t.FillRoundedRectangle(&body, self.brush(fill));
        if id != DONE && !switch {
            let (edge, thick) = if on { (BLUE, 2.0) } else { (EDGE, 1.0) };
            t.DrawRoundedRectangle(&body, self.brush(edge), thick * self.scale, None);
        }
        let is_language = (LANGUAGES..AUTOSTART).contains(&id);
        let language = if is_language { Language::ALL[(id - LANGUAGES) as usize] } else { s.language };
        let name = label(id, s.language);
        let mut style = Style { language, size: if is_language { 13.0 } else { 14.0 }, bold: on || id == DONE, ink: if id == DONE { CARD_FILL } else { INK }, align: DWRITE_TEXT_ALIGNMENT_CENTER };
        let mut area = self.round(4.0, 0.0, w - 8.0, h, 0.0, 0.0).rect;
        if (PETS..SIZES).contains(&id) {
            let left = (w - PICTURE.0 as f32) / 2.0;
            let picture = self.round(left, 2.0, PICTURE.0 as f32, PICTURE.1 as f32, 0.0, 0.0).rect;
            t.DrawBitmap(&self.pictures[(id - PETS) as usize], Some(&picture), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            area.top = (h - 34.0) * self.scale;
            area.bottom = (h - 6.0) * self.scale;
        } else if switch {
            // Công tắc gạt.
            t.FillRoundedRectangle(&self.round(8.0, 12.0, 38.0, 20.0, 0.0, 10.0), self.brush(if on { BLUE } else { OFF }));
            t.FillRoundedRectangle(&self.round(if on { 29.0 } else { 11.0 }, 15.0, 14.0, 14.0, 0.0, 7.0), self.brush(CARD_FILL));
            area.left = 56.0 * self.scale;
            style.align = DWRITE_TEXT_ALIGNMENT_LEADING;
            style.bold = false;
        }
        self.text(name, area, style)?;
        if state(ODS_FOCUS) && !state(ODS_NOFOCUSRECT) {
            t.DrawRoundedRectangle(&self.round(0.0, 0.0, w, h, 1.0, 12.0), self.brush(INK), 1.5 * self.scale, None);
        }
        t.EndDraw(None, None)
    }
}

unsafe fn press(window: HWND, id: i32) {
    let mut s = settings::current();
    match id {
        DONE | 2 => {
            let _ = DestroyWindow(window);
            return;
        }
        AUTOSTART => {
            if settings::toggle_autostart().is_err() {
                MessageBoxW(Some(window), &HSTRING::from(s.language.text(Text::AutostartFailed)), w!("puwpet"), MB_ICONWARNING);
            }
            PANEL.with_borrow_mut(|p| p.as_mut().unwrap().autostart = settings::autostart());
        }
        GITHUB => {
            ShellExecuteW(Some(window), w!("open"), w!("https://github.com/erikpuw/puwpet"), None, None, SW_SHOWNORMAL);
            return;
        }
        DOT => s.dot = !s.dot,
        FLAT => s.flat = !s.flat,
        LANGUAGES..=305 => s.language = Language::ALL[(id - LANGUAGES) as usize],
        SIZES..=202 => s.size = Size::ALL[(id - SIZES) as usize],
        PETS..=105 => s.pet = Pet::ALL[(id - PETS) as usize],
        _ => return,
    }
    let before = settings::current();
    if s != before {
        if let Err(error) = settings::change(s) {
            MessageBoxW(Some(window), &HSTRING::from(error.message()), w!("puwpet"), MB_ICONWARNING);
        }
        name_buttons(window);
        if s.flat != before.flat {
            let _ = PANEL.with_borrow_mut(|p| p.as_mut().unwrap().draw_pictures());
        }
    }
    let _ = RedrawWindow(Some(window), None, None, RDW_INVALIDATE | RDW_ALLCHILDREN);
}

extern "system" fn window_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match message {
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(window, &mut paint);
                let mut bounds = RECT::default();
                let _ = GetClientRect(window, &mut bounds);
                PANEL.with_borrow(|p| p.as_ref().map(|p| p.draw_window(dc, &bounds)));
                let _ = EndPaint(window, &paint);
                LRESULT(0)
            }
            // Đã tô nền khi vẽ, bỏ bước xóa để không nháy.
            WM_ERASEBKGND => LRESULT(1),
            WM_DRAWITEM => {
                let item = &*(lparam.0 as *const DRAWITEMSTRUCT);
                PANEL.with_borrow(|p| p.as_ref().map(|p| p.draw_button(item)));
                LRESULT(1)
            }
            WM_COMMAND => {
                // Bấm nhanh hai lần gửi mã khác, vẫn tính là một lần bấm.
                if matches!((wparam.0 >> 16) as u32, BN_CLICKED | BN_DOUBLECLICKED) {
                    press(window, (wparam.0 & 0xffff) as i32);
                }
                LRESULT(0)
            }
            WM_SETCURSOR if wparam.0 != window.0 as usize => {
                SetCursor(LoadCursorW(None, IDC_HAND).ok());
                LRESULT(1)
            }
            WM_DPICHANGED => {
                let to = &*(lparam.0 as *const RECT);
                let _ = SetWindowPos(window, None, to.left, to.top, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                // Lấy ra khỏi ô chứa vì đổi cỡ sẽ gọi lại hàm này để vẽ.
                if let Some(mut panel) = PANEL.with_borrow_mut(Option::take) {
                    let _ = panel.fit(window);
                    PANEL.with_borrow_mut(|p| *p = Some(panel));
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(window, message, wparam, lparam),
        }
    }
}
