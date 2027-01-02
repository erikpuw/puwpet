//! Cửa sổ cài đặt. Chạy ở luồng riêng nên thú cưng vẫn chạy khi cửa sổ đang mở.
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
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_numerics::Vector2;

// Bố cục theo điểm ảnh logic ở màn hình 100%.
const WIDTH: i32 = 760;
const HEIGHT: i32 = 620;
const SIDEBAR_W: f32 = 188.0;
const CONTENT_X: f32 = 212.0;
const CONTENT_W: f32 = 524.0;
const FOOTER_Y: f32 = 556.0;

// Vùng lưới thú cưng cuộn độc lập.
const PET_VIEW_TOP: f32 = 112.0;
const PET_VIEW_BOTTOM: f32 = 462.0;
const PET_CARD_W: f32 = 162.0;
const PET_CARD_H: f32 = 154.0;
const PET_GAP: f32 = 13.0;
const PET_PIC: (f32, f32) = (108.0, 102.0);
const SCROLL_W: f32 = 5.0;
const SCROLL_X: f32 = CONTENT_X + CONTENT_W - SCROLL_W - 1.0;

const LANG_BTN: (f32, f32, f32, f32) = (506.0, 103.0, 214.0, 40.0);
const DONE_BTN: (f32, f32, f32, f32) = (624.0, 568.0, 112.0, 40.0);
const QUIT_BTN: (f32, f32, f32, f32) = (612.0, 288.0, 108.0, 38.0);
const GITHUB_BTN: (f32, f32, f32, f32) = (356.0, 166.0, 104.0, 36.0);
const WEBSITE_BTN: (f32, f32, f32, f32) = (470.0, 166.0, 104.0, 36.0);

// Bảng màu giấy ấm.
const PAPER: u32 = 0xFBF6EE;
const SIDEBAR: u32 = 0xF3ECE0;
const SIDEBAR_HOVER: u32 = 0xEAE0D0;
const CARD_FILL: u32 = 0xFFFFFF;
const PRESSED: u32 = 0xF1E7D8;
const EDGE: u32 = 0xE0D2BF;
const EDGE_SOFT: u32 = 0xE8DCCB;
const INK: u32 = 0x3B2A23;
const INK_SUB: u32 = 0x5A483E;
const FAINT: u32 = 0x75665A;
const BLUE: u32 = 0x1F66B5;
const BLUE_HOVER: u32 = 0x195496;
const BLUE_SOFT: u32 = 0xE6F1FC;
const OFF: u32 = 0x8A7A6D;
const SCROLL: u32 = 0xD5C3AC;
const SCROLL_HOVER: u32 = 0xBFA98E;
const DANGER: u32 = 0xB83227;
const DANGER_HOVER: u32 = 0xC43E2F;
const DANGER_BG: u32 = 0xFDF2F0;
const DANGER_EDGE: u32 = 0xE9BEB8;

const PICTURE_PX: (f32, f32) = (106.0, 100.0);

static OPENING: AtomicBool = AtomicBool::new(false);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static MAIN_WINDOW: AtomicIsize = AtomicIsize::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Pets,
    Display,
    System,
    About,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Pets, Tab::Display, Tab::System, Tab::About];

    fn label(self, language: Language) -> &'static str {
        language.text(match self {
            Tab::Pets => Text::NavPets,
            Tab::Display => Text::NavDisplay,
            Tab::System => Text::NavSystem,
            Tab::About => Text::About,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PetFilter {
    All,
    Cats,
    Dogs,
}

impl PetFilter {
    const ALL: [PetFilter; 3] = [PetFilter::All, PetFilter::Cats, PetFilter::Dogs];

    fn matches(self, pet: Pet) -> bool {
        match self {
            PetFilter::All => true,
            PetFilter::Cats => !pet.is_dog(),
            PetFilter::Dogs => pet.is_dog(),
        }
    }

    fn text(self, language: Language) -> &'static str {
        language.text(match self {
            PetFilter::All => Text::FilterAll,
            PetFilter::Cats => Text::FilterCats,
            PetFilter::Dogs => Text::FilterDogs,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    Nav(Tab),
    Filter(PetFilter),
    Pet(Pet),
    ScrollThumb,
    Size(Size),
    Dot,
    Flat,
    Language,
    Autostart,
    Quit,
    GitHub,
    Website,
    Done,
}

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    const fn from_tuple(t: (f32, f32, f32, f32)) -> Self {
        Self { x: t.0, y: t.1, w: t.2, h: t.3 }
    }
    fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

/// Mở cửa sổ cài đặt, hoặc đưa cửa sổ đang mở lên trước.
pub fn open(owner: HWND) {
    MAIN_WINDOW.store(owner.0 as isize, Ordering::SeqCst);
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
    stroke: ID2D1StrokeStyle,
    write: IDWriteFactory,
    pictures: Vec<ID2D1Bitmap>,
    autostart: bool,
    tab: Tab,
    filter: PetFilter,
    scroll: f32,
    drag_scroll: Option<(f32, f32)>,
    hovered: Option<Hit>,
    pressed: Option<Hit>,
    popup_open: bool,
    tracking_mouse: bool,
}

struct LangPopup {
    current: Language,
    hovered: Option<usize>,
    picked: Option<Language>,
    done: bool,
    width: f32,
    height: f32,
}

thread_local! {
    static PANEL: RefCell<Option<Panel>> = const { RefCell::new(None) };
    static POPUP: RefCell<Option<LangPopup>> = const { RefCell::new(None) };
}

struct Style {
    language: Language,
    size: f32,
    bold: bool,
    ink: u32,
    align: DWRITE_TEXT_ALIGNMENT,
    wrap: bool,
}

impl Style {
    fn line(language: Language, size: f32, bold: bool, ink: u32, align: DWRITE_TEXT_ALIGNMENT) -> Self {
        Self { language, size, bold, ink, align, wrap: false }
    }
}

fn color(hex: u32) -> D2D1_COLOR_F {
    let part = |shift: u32| (hex >> shift & 255) as f32 / 255.0;
    D2D1_COLOR_F { r: part(16), g: part(8), b: part(0), a: 1.0 }
}

unsafe fn work_area(monitor: HMONITOR) -> RECT {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let _ = GetMonitorInfoW(monitor, &mut info);
    info.rcWork
}

fn filtered_pets(filter: PetFilter) -> Vec<Pet> {
    Pet::ALL.into_iter().filter(|&p| filter.matches(p)).collect()
}

fn content_height(count: usize) -> f32 {
    let rows = count.div_ceil(3);
    if rows == 0 {
        0.0
    } else {
        rows as f32 * PET_CARD_H + (rows - 1) as f32 * PET_GAP
    }
}

fn nav_rect(i: usize) -> Rect {
    Rect::new(12.0, 14.0 + i as f32 * 44.0, SIDEBAR_W - 24.0, 40.0)
}

fn filter_rect(i: usize) -> Rect {
    // 3 nút lọc căn trái thành hàng riêng dưới tiêu đề, ngay trên lưới thú cưng.
    let widths = [82.0, 68.0, 68.0];
    let gap = 8.0;
    let mut x = CONTENT_X;
    for w in widths.iter().take(i) {
        x += *w + gap;
    }
    Rect::new(x, 72.0, widths[i], 28.0)
}

fn size_rect(i: usize) -> Rect {
    let gap = 10.0;
    let w = (CONTENT_W - gap * 2.0) / 3.0;
    Rect::new(CONTENT_X + i as f32 * (w + gap), 500.0, w, 36.0)
}

fn switch_rect(card_y: f32, card_h: f32) -> Rect {
    Rect::new(CONTENT_X + CONTENT_W - 18.0 - 42.0, card_y + (card_h - 24.0) / 2.0, 42.0, 24.0)
}

impl Panel {
    fn max_scroll(&self) -> f32 {
        let count = filtered_pets(self.filter).len();
        (content_height(count) - (PET_VIEW_BOTTOM - PET_VIEW_TOP - 8.0)).max(0.0)
    }

    fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.clamp(0.0, self.max_scroll());
    }

    fn scroll_thumb(&self) -> Option<Rect> {
        let max = self.max_scroll();
        if max <= 0.0 {
            return None;
        }
        let view_h = PET_VIEW_BOTTOM - PET_VIEW_TOP - 8.0;
        let total_h = view_h + max;
        let thumb_h = (view_h * (view_h / total_h)).max(32.0);
        let track_h = view_h - thumb_h;
        let y = PET_VIEW_TOP + 4.0 + (self.scroll / max) * track_h;
        Some(Rect::new(SCROLL_X, y, SCROLL_W, thumb_h))
    }

    fn hit_test(&self, x: f32, y: f32) -> Option<Hit> {
        for (i, &tab) in Tab::ALL.iter().enumerate() {
            if nav_rect(i).contains(x, y) {
                return Some(Hit::Nav(tab));
            }
        }
        if Rect::from_tuple(DONE_BTN).contains(x, y) {
            return Some(Hit::Done);
        }
        match self.tab {
            Tab::Pets => {
                for (i, &filter) in PetFilter::ALL.iter().enumerate() {
                    if filter_rect(i).contains(x, y) {
                        return Some(Hit::Filter(filter));
                    }
                }
                for (i, &size) in Size::ALL.iter().enumerate() {
                    if size_rect(i).contains(x, y) {
                        return Some(Hit::Size(size));
                    }
                }
                if let Some(thumb) = self.scroll_thumb() {
                    if Rect::new(thumb.x - 4.0, thumb.y, thumb.w + 8.0, thumb.h).contains(x, y) {
                        return Some(Hit::ScrollThumb);
                    }
                }
                if Rect::new(CONTENT_X, PET_VIEW_TOP, CONTENT_W - 12.0, PET_VIEW_BOTTOM - PET_VIEW_TOP).contains(x, y) {
                    for (i, pet) in filtered_pets(self.filter).into_iter().enumerate() {
                        let col = (i % 3) as f32;
                        let row = (i / 3) as f32;
                        let rx = CONTENT_X + col * (PET_CARD_W + PET_GAP);
                        let ry = PET_VIEW_TOP + 2.0 + row * (PET_CARD_H + PET_GAP) - self.scroll;
                        if Rect::new(rx, ry, PET_CARD_W, PET_CARD_H).contains(x, y) {
                            return Some(Hit::Pet(pet));
                        }
                    }
                }
            }
            Tab::Display => {
                if Rect::new(CONTENT_X, 84.0, CONTENT_W, 74.0).contains(x, y) {
                    return Some(Hit::Dot);
                }
                if Rect::new(CONTENT_X, 172.0, CONTENT_W, 74.0).contains(x, y) {
                    return Some(Hit::Flat);
                }
            }
            Tab::System => {
                if Rect::from_tuple(LANG_BTN).contains(x, y) {
                    return Some(Hit::Language);
                }
                if Rect::new(CONTENT_X, 176.0, CONTENT_W, 78.0).contains(x, y) {
                    return Some(Hit::Autostart);
                }
                if Rect::from_tuple(QUIT_BTN).contains(x, y) {
                    return Some(Hit::Quit);
                }
            }
            Tab::About => {
                if Rect::from_tuple(GITHUB_BTN).contains(x, y) {
                    return Some(Hit::GitHub);
                }
                if Rect::from_tuple(WEBSITE_BTN).contains(x, y) {
                    return Some(Hit::Website);
                }
            }
        }
        None
    }

    unsafe fn fit(&mut self, window: HWND) -> Result<()> {
        let dpi = GetDpiForWindow(window);
        let style = WINDOW_STYLE(GetWindowLongW(window, GWL_STYLE) as u32);
        let mut frame = RECT::default();
        AdjustWindowRectExForDpi(&mut frame, style, false, WS_EX_LEFT, dpi)?;
        let (extra_x, extra_y) = (frame.right - frame.left, frame.bottom - frame.top);
        let work = work_area(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST));
        self.scale = (dpi as f32 / 96.0).min((work.bottom - work.top - extra_y) as f32 / HEIGHT as f32);
        let k = |v: i32| (v as f32 * self.scale).round() as i32;
        SetWindowPos(window, None, 0, 0, k(WIDTH) + extra_x, k(HEIGHT) + extra_y, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE)?;
        self.draw_pictures()?;
        let _ = InvalidateRect(Some(window), None, false);
        Ok(())
    }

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
        let zoom = self.scale * PICTURE_PX.0 / VIEW.0;
        let (width, height) = ((VIEW.0 * zoom).round() as u32, (VIEW.1 * zoom).round() as u32);
        let mut pixels = vec![0; (width * height * 4) as usize];
        renderer.draw(&cat, pet, width, height, settings::current().flat, &mut pixels)?;
        let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
        let properties = D2D1_BITMAP_PROPERTIES { pixelFormat: format, dpiX: 96.0, dpiY: 96.0 };
        self.target.CreateBitmap(D2D_SIZE_U { width, height }, Some(pixels.as_ptr().cast()), width * 4, &properties)
    }

    unsafe fn brush(&self, hex: u32) -> &ID2D1SolidColorBrush {
        self.brush.SetColor(&color(hex));
        &self.brush
    }

    fn rect(&self, r: Rect) -> D2D_RECT_F {
        let k = self.scale;
        D2D_RECT_F { left: r.x * k, top: r.y * k, right: (r.x + r.w) * k, bottom: (r.y + r.h) * k }
    }

    fn round(&self, r: Rect, inset: f32, radius: f32) -> D2D1_ROUNDED_RECT {
        let k = self.scale;
        let rect = D2D_RECT_F {
            left: (r.x + inset) * k,
            top: (r.y + inset) * k,
            right: (r.x + r.w - inset) * k,
            bottom: (r.y + r.h - inset) * k,
        };
        D2D1_ROUNDED_RECT { rect, radiusX: radius * k, radiusY: radius * k }
    }

    unsafe fn fill_round(&self, r: Rect, inset: f32, radius: f32, hex: u32) {
        self.target.FillRoundedRectangle(&self.round(r, inset, radius), self.brush(hex));
    }

    unsafe fn stroke_round(&self, r: Rect, inset: f32, radius: f32, hex: u32, width: f32) {
        self.target.DrawRoundedRectangle(&self.round(r, inset, radius), self.brush(hex), width * self.scale, None);
    }

    unsafe fn line(&self, from: (f32, f32), to: (f32, f32), hex: u32, width: f32) {
        let k = self.scale;
        let p = |(x, y): (f32, f32)| Vector2 { X: x * k, Y: y * k };
        self.target.DrawLine(p(from), p(to), self.brush(hex), width * k, Some(&self.stroke));
    }

    unsafe fn circle(&self, x: f32, y: f32, r: f32, hex: u32, width: f32, fill: bool) {
        let k = self.scale;
        let e = D2D1_ELLIPSE { point: Vector2 { X: x * k, Y: y * k }, radiusX: r * k, radiusY: r * k };
        if fill {
            self.target.FillEllipse(&e, self.brush(hex));
        } else {
            self.target.DrawEllipse(&e, self.brush(hex), width * k, None);
        }
    }

    unsafe fn globe(&self, x: f32, y: f32, hex: u32) {
        const R: f32 = 6.2;
        let k = self.scale;
        for rx in [R, 2.6] {
            let ring = D2D1_ELLIPSE { point: Vector2 { X: x * k, Y: y * k }, radiusX: rx * k, radiusY: R * k };
            self.target.DrawEllipse(&ring, self.brush(hex), 1.25 * k, None);
        }
        self.line((x - R, y), (x + R, y), hex, 1.25);
    }

    unsafe fn checkmark(&self, x: f32, y: f32, hex: u32, width: f32) {
        self.line((x + 3.2, y + 7.8), (x + 6.3, y + 11.0), hex, width);
        self.line((x + 6.3, y + 11.0), (x + 12.0, y + 4.8), hex, width);
    }

    unsafe fn nav_icon(&self, tab: Tab, cx: f32, cy: f32, hex: u32) {
        match tab {
            Tab::Pets => {
                // Dấu chân thú nhỏ gọn.
                self.circle(cx, cy + 2.2, 3.2, hex, 1.4, false);
                self.circle(cx - 4.2, cy - 2.6, 1.4, hex, 0.0, true);
                self.circle(cx - 1.5, cy - 4.6, 1.4, hex, 0.0, true);
                self.circle(cx + 1.5, cy - 4.6, 1.4, hex, 0.0, true);
                self.circle(cx + 4.2, cy - 2.6, 1.4, hex, 0.0, true);
            }
            Tab::Display => {
                // Biểu tượng mặt trời / ánh sáng.
                self.circle(cx, cy, 3.2, hex, 1.4, false);
                for (dx, dy) in [(0.0, -6.5), (0.0, 6.5), (-6.5, 0.0), (6.5, 0.0), (-4.6, -4.6), (4.6, -4.6), (-4.6, 4.6), (4.6, 4.6)] {
                    let s = 0.72;
                    self.line((cx + dx * s, cy + dy * s), (cx + dx, cy + dy), hex, 1.3);
                }
            }
            Tab::System => {
                // Hai thanh gạt cài đặt.
                self.line((cx - 6.5, cy - 3.0), (cx + 6.5, cy - 3.0), hex, 1.4);
                self.circle(cx - 2.5, cy - 3.0, 2.0, SIDEBAR, 0.0, true);
                self.circle(cx - 2.5, cy - 3.0, 2.0, hex, 1.4, false);
                self.line((cx - 6.5, cy + 3.0), (cx + 6.5, cy + 3.0), hex, 1.4);
                self.circle(cx + 2.5, cy + 3.0, 2.0, SIDEBAR, 0.0, true);
                self.circle(cx + 2.5, cy + 3.0, 2.0, hex, 1.4, false);
            }
            Tab::About => {
                // Chữ i trong vòng tròn.
                self.circle(cx, cy, 6.5, hex, 1.4, false);
                self.circle(cx, cy - 3.0, 0.9, hex, 0.0, true);
                self.line((cx, cy - 0.3), (cx, cy + 3.5), hex, 1.5);
            }
        }
    }

    unsafe fn power_icon(&self, cx: f32, cy: f32, hex: u32) {
        self.line((cx, cy - 6.0), (cx, cy - 0.5), hex, 1.6);
        let k = self.scale;
        let pts = 18;
        let r = 5.4;
        for i in 0..pts {
            let a0 = -std::f32::consts::FRAC_PI_2 + 0.65 + (i as f32 / pts as f32) * (std::f32::consts::TAU - 1.3);
            let a1 = -std::f32::consts::FRAC_PI_2 + 0.65 + ((i + 1) as f32 / pts as f32) * (std::f32::consts::TAU - 1.3);
            let p0 = Vector2 { X: (cx + r * a0.cos()) * k, Y: (cy + r * a0.sin()) * k };
            let p1 = Vector2 { X: (cx + r * a1.cos()) * k, Y: (cy + r * a1.sin()) * k };
            self.target.DrawLine(p0, p1, self.brush(hex), 1.5 * k, Some(&self.stroke));
        }
    }

    unsafe fn text(&self, text: &str, r: Rect, style: Style) -> Result<()> {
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
        format.SetWordWrapping(if style.wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
        format.SetTextAlignment(style.align)?;
        let utf16: Vec<u16> = text.encode_utf16().collect();
        self.target.DrawText(&utf16, &format, &self.rect(r), self.brush(style.ink), D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL);
        Ok(())
    }

    unsafe fn draw_switch(&self, r: Rect, on: bool) {
        self.fill_round(r, 0.0, r.h / 2.0, if on { BLUE } else { OFF });
        let knob_x = if on { r.x + r.w - 3.0 - 18.0 } else { r.x + 3.0 };
        self.fill_round(Rect::new(knob_x, r.y + 3.0, 18.0, 18.0), 0.0, 9.0, CARD_FILL);
    }

    unsafe fn draw_toggle_card(&self, y: f32, h: f32, title: &str, desc: &str, on: bool, hovered: bool, language: Language) -> Result<()> {
        let card = Rect::new(CONTENT_X, y, CONTENT_W, h);
        self.fill_round(card, 0.0, 12.0, if hovered { 0xFCF9F4 } else { CARD_FILL });
        self.stroke_round(card, 0.5, 12.0, EDGE, 1.0);
        self.text(title, Rect::new(card.x + 18.0, y + 14.0, card.w - 86.0, 24.0), Style::line(language, 14.0, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text(desc, Rect::new(card.x + 18.0, y + 38.0, card.w - 86.0, 24.0), Style::line(language, 12.0, false, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.draw_switch(switch_rect(y, h), on);
        Ok(())
    }

    unsafe fn draw_window(&self, dc: HDC, bounds: &RECT) -> Result<()> {
        let s = settings::current();
        let language = s.language;
        self.target.BindDC(dc, bounds)?;
        self.target.BeginDraw();
        self.target.Clear(Some(&color(PAPER)));

        // Sidebar trái.
        self.target.FillRectangle(&self.rect(Rect::new(0.0, 0.0, SIDEBAR_W, HEIGHT as f32)), self.brush(SIDEBAR));
        self.line((SIDEBAR_W, 0.0), (SIDEBAR_W, HEIGHT as f32), EDGE, 1.0);

        for (i, &tab) in Tab::ALL.iter().enumerate() {
            let r = nav_rect(i);
            let active = tab == self.tab;
            let hovered = self.hovered == Some(Hit::Nav(tab));
            if active || hovered {
                self.fill_round(r, 0.0, 10.0, if active { BLUE_SOFT } else { SIDEBAR_HOVER });
            }
            if active {
                self.fill_round(Rect::new(r.x, r.y + 10.0, 3.0, r.h - 20.0), 0.0, 1.5, BLUE);
            }
            let ink = if active { BLUE } else if hovered { INK } else { INK_SUB };
            self.nav_icon(tab, r.x + 21.0, r.y + r.h / 2.0, ink);
            self.text(tab.label(language), Rect::new(r.x + 39.0, r.y, r.w - 46.0, r.h), Style::line(language, 13.5, active, ink, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        }

        // Thẻ thú cưng đang chọn ở đáy sidebar.
        self.text(language.text(Text::Selected), Rect::new(16.0, 526.0, SIDEBAR_W - 32.0, 18.0), Style::line(language, 11.5, true, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        let mini = Rect::new(12.0, 548.0, SIDEBAR_W - 24.0, 60.0);
        self.fill_round(mini, 0.0, 12.0, CARD_FILL);
        self.stroke_round(mini, 0.5, 12.0, EDGE, 1.0);
        let av = Rect::new(mini.x + 10.0, mini.y + 10.0, 40.0, 40.0);
        self.fill_round(av, 0.0, 8.0, BLUE_SOFT);
        self.target.DrawBitmap(&self.pictures[s.pet as usize], Some(&self.rect(Rect::new(av.x + 2.0, av.y + 2.0, 36.0, 36.0))), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
        self.text(language.pet(s.pet), Rect::new(av.x + 50.0, mini.y + 11.0, mini.w - 66.0, 20.0), Style::line(language, 12.5, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text(language.size(s.size), Rect::new(av.x + 50.0, mini.y + 31.0, mini.w - 66.0, 18.0), Style::line(language, 11.5, false, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;

        // Nội dung theo mục đang chọn.
        match self.tab {
            Tab::Pets => self.draw_pets_tab(s)?,
            Tab::Display => self.draw_display_tab(s)?,
            Tab::System => self.draw_system_tab(s)?,
            Tab::About => self.draw_about_tab(s)?,
        }

        // Chân trang cố định: puwpet vX.Y.Z · puw3D-engine + nút Xong.
        self.line((SIDEBAR_W, FOOTER_Y), (WIDTH as f32, FOOTER_Y), EDGE, 1.0);
        self.text(concat!("puwpet v", env!("CARGO_PKG_VERSION")), Rect::new(CONTENT_X, FOOTER_Y, 84.0, 64.0), Style::line(Language::En, 12.5, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text("· puw3D-engine", Rect::new(CONTENT_X + 84.0, FOOTER_Y, 160.0, 64.0), Style::line(Language::En, 12.5, false, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;

        let done = Rect::from_tuple(DONE_BTN);
        let done_fill = if self.pressed == Some(Hit::Done) {
            INK
        } else if self.hovered == Some(Hit::Done) {
            BLUE_HOVER
        } else {
            BLUE
        };
        self.fill_round(done, 0.0, 10.0, done_fill);
        self.text(language.text(Text::Done), done, Style::line(language, 14.0, true, CARD_FILL, DWRITE_TEXT_ALIGNMENT_CENTER))?;

        self.target.EndDraw(None, None)
    }

    unsafe fn draw_pets_tab(&self, s: Settings) -> Result<()> {
        let language = s.language;
        self.text(language.text(Text::ChoosePet), Rect::new(CONTENT_X, 20.0, CONTENT_W, 26.0), Style::line(language, 18.0, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text(language.text(Text::ChoosePetSub), Rect::new(CONTENT_X, 46.0, CONTENT_W, 20.0), Style::line(language, 12.0, false, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;

        for (i, &filter) in PetFilter::ALL.iter().enumerate() {
            let r = filter_rect(i);
            let active = self.filter == filter;
            let hovered = self.hovered == Some(Hit::Filter(filter));
            let count = filtered_pets(filter).len();
            self.fill_round(r, 0.0, 14.0, if active { INK } else if hovered { PRESSED } else { CARD_FILL });
            if !active {
                self.stroke_round(r, 0.5, 14.0, EDGE, 1.0);
            }
            let caption = format!("{} {}", filter.text(language), count);
            self.text(&caption, r, Style::line(language, 12.0, active, if active { PAPER } else { INK_SUB }, DWRITE_TEXT_ALIGNMENT_CENTER))?;
        }

        // Khung cắt riêng cho lưới thú cưng để cuộn không lấn sang bộ lọc hay chọn kích thước.
        let clip = self.rect(Rect::new(CONTENT_X - 2.0, PET_VIEW_TOP, CONTENT_W + 4.0, PET_VIEW_BOTTOM - PET_VIEW_TOP));
        self.target.PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        for (i, pet) in filtered_pets(self.filter).into_iter().enumerate() {
            let col = (i % 3) as f32;
            let row = (i / 3) as f32;
            let card = Rect::new(CONTENT_X + col * (PET_CARD_W + PET_GAP), PET_VIEW_TOP + 2.0 + row * (PET_CARD_H + PET_GAP) - self.scroll, PET_CARD_W, PET_CARD_H);
            if card.y + card.h < PET_VIEW_TOP || card.y > PET_VIEW_BOTTOM {
                continue;
            }
            let selected = pet == s.pet;
            let hovered = self.hovered == Some(Hit::Pet(pet));
            self.fill_round(card, 0.5, 12.0, if selected { BLUE_SOFT } else if hovered { 0xF8F3EB } else { CARD_FILL });
            self.stroke_round(card, if selected { 1.0 } else { 0.5 }, 12.0, if selected { BLUE } else { EDGE }, if selected { 2.0 } else { 1.0 });
            let px = card.x + (card.w - PET_PIC.0) / 2.0;
            self.target.DrawBitmap(&self.pictures[pet as usize], Some(&self.rect(Rect::new(px, card.y + 8.0, PET_PIC.0, PET_PIC.1))), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            self.text(language.pet(pet), Rect::new(card.x + 8.0, card.y + card.h - 36.0, card.w - 16.0, 28.0), Style::line(language, 13.0, selected, if selected { BLUE } else { INK }, DWRITE_TEXT_ALIGNMENT_CENTER))?;
            if selected {
                let bx = card.x + card.w - 26.0;
                let by = card.y + 8.0;
                self.circle(bx + 9.0, by + 9.0, 9.0, BLUE, 0.0, true);
                self.checkmark(bx + 1.5, by + 1.0, CARD_FILL, 1.8);
            }
        }
        self.target.PopAxisAlignedClip();

        // Thanh cuộn mảnh chỉ xuất hiện khi danh sách vượt chiều cao khung.
        if let Some(thumb) = self.scroll_thumb() {
            let hovered = self.hovered == Some(Hit::ScrollThumb) || self.drag_scroll.is_some();
            self.fill_round(thumb, 0.0, SCROLL_W / 2.0, if hovered { SCROLL_HOVER } else { SCROLL });
        }

        // Vùng chọn kích thước cố định phía dưới.
        self.line((CONTENT_X, 468.0), (CONTENT_X + CONTENT_W, 468.0), EDGE_SOFT, 1.0);
        self.text(&language.text(Text::Size).to_uppercase(), Rect::new(CONTENT_X, 476.0, 240.0, 20.0), Style::line(language, 11.5, true, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        for (i, &size) in Size::ALL.iter().enumerate() {
            let r = size_rect(i);
            let selected = size == s.size;
            let hovered = self.hovered == Some(Hit::Size(size));
            self.fill_round(r, 0.5, 9.0, if selected { BLUE_SOFT } else if hovered { PRESSED } else { CARD_FILL });
            self.stroke_round(r, if selected { 1.0 } else { 0.5 }, 9.0, if selected { BLUE } else { EDGE }, if selected { 2.0 } else { 1.0 });
            self.text(language.size(size), r, Style::line(language, 13.0, selected, if selected { BLUE } else { INK }, DWRITE_TEXT_ALIGNMENT_CENTER))?;
        }
        Ok(())
    }

    unsafe fn draw_display_tab(&self, s: Settings) -> Result<()> {
        let language = s.language;
        self.text(language.text(Text::NavDisplay), Rect::new(CONTENT_X, 20.0, CONTENT_W, 26.0), Style::line(language, 18.0, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text(language.text(Text::DisplaySub), Rect::new(CONTENT_X, 46.0, CONTENT_W, 20.0), Style::line(language, 12.0, false, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.draw_toggle_card(84.0, 74.0, language.text(Text::Dot), language.text(Text::DotDesc), s.dot, self.hovered == Some(Hit::Dot), language)?;
        self.draw_toggle_card(172.0, 74.0, language.text(Text::Flat), language.text(Text::FlatDesc), s.flat, self.hovered == Some(Hit::Flat), language)?;
        Ok(())
    }

    unsafe fn draw_system_tab(&self, s: Settings) -> Result<()> {
        let language = s.language;
        self.text(language.text(Text::NavSystem), Rect::new(CONTENT_X, 20.0, CONTENT_W, 26.0), Style::line(language, 18.0, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text(language.text(Text::SystemSub), Rect::new(CONTENT_X, 46.0, CONTENT_W, 20.0), Style::line(language, 12.0, false, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;

        // Thẻ Ngôn ngữ + nút bảng chọn Direct2D.
        let lang_card = Rect::new(CONTENT_X, 84.0, CONTENT_W, 78.0);
        self.fill_round(lang_card, 0.0, 12.0, CARD_FILL);
        self.stroke_round(lang_card, 0.5, 12.0, EDGE, 1.0);
        self.text(language.text(Text::Language), Rect::new(lang_card.x + 18.0, lang_card.y + 16.0, 260.0, 24.0), Style::line(language, 14.0, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text(language.text(Text::LanguageDesc), Rect::new(lang_card.x + 18.0, lang_card.y + 40.0, 264.0, 28.0), Style { language, size: 12.0, bold: false, ink: FAINT, align: DWRITE_TEXT_ALIGNMENT_LEADING, wrap: true })?;

        let btn = Rect::from_tuple(LANG_BTN);
        let btn_hovered = self.hovered == Some(Hit::Language);
        self.fill_round(btn, 0.0, 10.0, if self.popup_open { PRESSED } else if btn_hovered { 0xFAF5ED } else { CARD_FILL });
        self.stroke_round(btn, 0.5, 10.0, if self.popup_open { BLUE } else { EDGE }, if self.popup_open { 1.5 } else { 1.0 });
        self.globe(btn.x + 19.0, btn.y + btn.h / 2.0, INK);
        self.text(language.name(), Rect::new(btn.x + 34.0, btn.y, btn.w - 60.0, btn.h), Style::line(language, 13.5, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        let tip = (btn.x + btn.w - 16.0, btn.y + btn.h / 2.0 + 2.0);
        self.line((tip.0 - 4.0, tip.1 - 4.0), tip, FAINT, 1.4);
        self.line(tip, (tip.0 + 4.0, tip.1 - 4.0), FAINT, 1.4);

        // Thẻ Chạy cùng Windows.
        self.draw_toggle_card(176.0, 78.0, language.text(Text::Autostart), language.text(Text::AutostartDesc), self.autostart, self.hovered == Some(Hit::Autostart), language)?;

        // Thẻ Thoát ứng dụng.
        let quit_card = Rect::new(CONTENT_X, 268.0, CONTENT_W, 78.0);
        self.fill_round(quit_card, 0.0, 12.0, CARD_FILL);
        self.stroke_round(quit_card, 0.5, 12.0, EDGE, 1.0);
        self.text(language.text(Text::Quit), Rect::new(quit_card.x + 18.0, quit_card.y + 16.0, 350.0, 24.0), Style::line(language, 14.0, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text(language.text(Text::QuitDesc), Rect::new(quit_card.x + 18.0, quit_card.y + 40.0, 356.0, 24.0), Style::line(language, 12.0, false, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;

        let qb = Rect::from_tuple(QUIT_BTN);
        let q_hover = self.hovered == Some(Hit::Quit) || self.pressed == Some(Hit::Quit);
        self.fill_round(qb, 0.0, 10.0, if q_hover { DANGER_HOVER } else { DANGER_BG });
        self.stroke_round(qb, 0.5, 10.0, if q_hover { DANGER_HOVER } else { DANGER_EDGE }, 1.0);
        let q_ink = if q_hover { CARD_FILL } else { DANGER };
        self.power_icon(qb.x + 22.0, qb.y + qb.h / 2.0, q_ink);
        self.text(language.text(Text::Quit), Rect::new(qb.x + 34.0, qb.y, qb.w - 42.0, qb.h), Style::line(language, 13.0, true, q_ink, DWRITE_TEXT_ALIGNMENT_CENTER))?;
        Ok(())
    }

    unsafe fn draw_about_tab(&self, s: Settings) -> Result<()> {
        let language = s.language;
        self.text(language.text(Text::About), Rect::new(CONTENT_X, 20.0, CONTENT_W, 26.0), Style::line(language, 18.0, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;

        let card = Rect::new(CONTENT_X, 66.0, CONTENT_W, 152.0);
        self.fill_round(card, 0.0, 16.0, CARD_FILL);
        self.stroke_round(card, 0.5, 16.0, EDGE, 1.0);

        let av = Rect::new(card.x + 24.0, card.y + 28.0, 96.0, 96.0);
        self.fill_round(av, 0.0, 16.0, SIDEBAR);
        self.stroke_round(av, 0.5, 16.0, EDGE, 1.0);
        self.target.DrawBitmap(&self.pictures[s.pet as usize], Some(&self.rect(Rect::new(av.x + 8.0, av.y + 8.0, 80.0, 80.0))), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);

        self.text(concat!("puwpet v", env!("CARGO_PKG_VERSION")), Rect::new(356.0, 90.0, 340.0, 28.0), Style::line(language, 19.0, true, INK, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        self.text(language.text(Text::AboutDesc), Rect::new(356.0, 120.0, 350.0, 36.0), Style { language, size: 13.0, bold: false, ink: FAINT, align: DWRITE_TEXT_ALIGNMENT_LEADING, wrap: true })?;

        let gh = Rect::from_tuple(GITHUB_BTN);
        self.fill_round(gh, 0.0, 10.0, if self.hovered == Some(Hit::GitHub) { PRESSED } else { CARD_FILL });
        self.stroke_round(gh, 0.5, 10.0, EDGE, 1.0);
        self.text("GitHub", gh, Style::line(Language::En, 13.0, true, INK, DWRITE_TEXT_ALIGNMENT_CENTER))?;
        let web = Rect::from_tuple(WEBSITE_BTN);
        self.fill_round(web, 0.0, 10.0, if self.hovered == Some(Hit::Website) { PRESSED } else { CARD_FILL });
        self.stroke_round(web, 0.5, 10.0, EDGE, 1.0);
        self.text("Website", web, Style::line(Language::En, 13.0, true, INK, DWRITE_TEXT_ALIGNMENT_CENTER))?;
        self.text("© 2026 erikpuw · MIT", Rect::new(586.0, 166.0, 136.0, 36.0), Style::line(language, 12.0, false, FAINT, DWRITE_TEXT_ALIGNMENT_LEADING))?;
        Ok(())
    }

    unsafe fn draw_popup(&self, dc: HDC, bounds: &RECT, popup: &LangPopup) -> Result<()> {
        const PAD: f32 = 5.0;
        const ROW: f32 = 34.0;
        self.target.BindDC(dc, bounds)?;
        self.target.BeginDraw();
        self.target.Clear(Some(&color(CARD_FILL)));
        let frame = Rect::new(0.0, 0.0, popup.width, popup.height);
        self.fill_round(frame, 0.5, 10.0, CARD_FILL);
        self.stroke_round(frame, 0.5, 10.0, EDGE, 1.0);
        let row_w = popup.width - PAD * 2.0;
        for (i, lang) in Language::ALL.into_iter().enumerate() {
            let y = PAD + i as f32 * ROW;
            let active = lang == popup.current;
            let hovered = popup.hovered == Some(i);
            if active || hovered {
                self.fill_round(Rect::new(PAD, y, row_w, ROW), 0.0, 7.0, if active { BLUE_SOFT } else { PRESSED });
            }
            self.text(lang.name(), Rect::new(PAD + 10.0, y, row_w - 38.0, ROW), Style::line(lang, 13.5, active, if active { BLUE } else { INK }, DWRITE_TEXT_ALIGNMENT_LEADING))?;
            if active {
                self.checkmark(PAD + row_w - 24.0, y + (ROW - 16.0) / 2.0, BLUE, 1.7);
            }
        }
        self.target.EndDraw(None, None)
    }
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
    let popup_class = WNDCLASSW {
        style: CS_DROPSHADOW,
        lpfnWndProc: Some(popup_proc),
        hInstance: instance,
        hCursor: LoadCursorW(None, IDC_HAND)?,
        lpszClassName: w!("puwpet-lang-popup"),
        ..Default::default()
    };
    RegisterClassW(&popup_class);

    let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
    let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE };
    let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, ..Default::default() })?;
    let brush = target.CreateSolidColorBrush(&color(INK), None)?;
    let stroke = factory.CreateStrokeStyle(
        &D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            ..Default::default()
        },
        None,
    )?;
    let mut panel = Panel {
        scale: 1.0,
        target,
        brush,
        stroke,
        write: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
        pictures: vec![],
        autostart: settings::autostart(),
        tab: Tab::Pets,
        filter: PetFilter::All,
        scroll: 0.0,
        drag_scroll: None,
        hovered: None,
        pressed: None,
        popup_open: false,
        tracking_mouse: false,
    };

    let language = settings::current().language;
    let title = HSTRING::from(format!("puwpet - {}", language.text(Text::Settings)));
    let window = CreateWindowExW(
        WS_EX_LEFT,
        w!("puwpet-settings"),
        &title,
        WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        WIDTH,
        HEIGHT,
        None,
        None,
        Some(instance),
        None,
    )?;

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
    WINDOW.store(window.0 as isize, Ordering::SeqCst);
    let _ = ShowWindow(window, SW_SHOW);
    let _ = SetForegroundWindow(window);

    let mut message = MSG::default();
    while GetMessageW(&mut message, None, 0, 0).as_bool() {
        let _ = TranslateMessage(&message);
        DispatchMessageW(&message);
    }
    PANEL.with_borrow_mut(|p| *p = None);
    crate::render::clear_ram();
    Ok(())
}

unsafe fn pick_language(window: HWND, current: Language) -> Option<Language> {
    const PAD: f32 = 5.0;
    const ROW: f32 = 34.0;
    let scale = PANEL.with_borrow(|p| p.as_ref().map_or(1.0, |p| p.scale));
    let k = |v: f32| (v * scale).round() as i32;
    let btn = Rect::from_tuple(LANG_BTN);
    let mut tl = POINT { x: k(btn.x), y: k(btn.y + btn.h) };
    let mut tr = POINT { x: k(btn.x), y: k(btn.y) };
    let _ = ClientToScreen(window, &mut tl);
    let _ = ClientToScreen(window, &mut tr);
    let work = work_area(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST));
    let (popup_w, popup_h) = (btn.w, PAD * 2.0 + ROW * Language::ALL.len() as f32);
    let (pw, ph) = (k(popup_w), k(popup_h));
    let x = tl.x;
    let y = if tl.y + k(4.0) + ph > work.bottom { tr.y - ph - k(4.0) } else { tl.y + k(4.0) };
    let initial = Language::ALL.iter().position(|&l| l == current);
    POPUP.with_borrow_mut(|slot| {
        *slot = Some(LangPopup { current, hovered: initial, picked: None, done: false, width: popup_w, height: popup_h });
    });
    PANEL.with_borrow_mut(|p| {
        if let Some(p) = p.as_mut() {
            p.popup_open = true;
        }
    });
    let _ = InvalidateRect(Some(window), None, false);
    let instance = HINSTANCE(GetModuleHandleW(None).ok()?.0);
    let popup = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        w!("puwpet-lang-popup"),
        None,
        WS_POPUP,
        x,
        y,
        pw,
        ph,
        Some(window),
        None,
        Some(instance),
        None,
    )
    .ok();
    let Some(popup) = popup else {
        PANEL.with_borrow_mut(|p| {
            if let Some(p) = p.as_mut() {
                p.popup_open = false;
            }
        });
        POPUP.with_borrow_mut(|slot| *slot = None);
        let _ = InvalidateRect(Some(window), None, false);
        return None;
    };
    let rgn = CreateRoundRectRgn(0, 0, pw + 1, ph + 1, k(20.0), k(20.0));
    let _ = SetWindowRgn(popup, Some(rgn), true);
    let _ = ShowWindow(popup, SW_SHOW);
    let _ = SetForegroundWindow(popup);
    let mut message = MSG::default();
    while !POPUP.with_borrow(|slot| slot.as_ref().is_none_or(|s| s.done)) {
        if !GetMessageW(&mut message, None, 0, 0).as_bool() {
            PostQuitMessage(message.wParam.0 as i32);
            break;
        }
        let _ = TranslateMessage(&message);
        DispatchMessageW(&message);
    }
    PANEL.with_borrow_mut(|p| {
        if let Some(p) = p.as_mut() {
            p.popup_open = false;
        }
    });
    let picked = POPUP.with_borrow_mut(|slot| slot.take().and_then(|s| s.picked));
    let _ = InvalidateRect(Some(window), None, false);
    picked
}

extern "system" fn popup_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    const PAD: f32 = 5.0;
    const ROW: f32 = 34.0;
    unsafe {
        match message {
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(window, &mut paint);
                let mut bounds = RECT::default();
                let _ = GetClientRect(window, &mut bounds);
                POPUP.with_borrow(|slot| {
                    if let Some(popup) = slot.as_ref() {
                        PANEL.with_borrow(|p| {
                            if let Some(panel) = p.as_ref() {
                                let _ = panel.draw_popup(dc, &bounds, popup);
                            }
                        });
                    }
                });
                let _ = EndPaint(window, &paint);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_MOUSEMOVE => {
                let scale = PANEL.with_borrow(|p| p.as_ref().map_or(1.0, |p| p.scale));
                let y = (lparam.0 >> 16) as i16 as f32 / scale;
                let row = if y >= PAD {
                    let i = ((y - PAD) / ROW) as usize;
                    (i < Language::ALL.len()).then_some(i)
                } else {
                    None
                };
                let changed = POPUP.with_borrow_mut(|slot| {
                    let Some(popup) = slot.as_mut() else { return false };
                    if popup.hovered != row {
                        popup.hovered = row;
                        true
                    } else {
                        false
                    }
                });
                if changed {
                    let _ = InvalidateRect(Some(window), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let scale = PANEL.with_borrow(|p| p.as_ref().map_or(1.0, |p| p.scale));
                let y = (lparam.0 >> 16) as i16 as f32 / scale;
                let row = if y >= PAD {
                    let i = ((y - PAD) / ROW) as usize;
                    (i < Language::ALL.len()).then_some(i)
                } else {
                    None
                };
                POPUP.with_borrow_mut(|slot| {
                    if let Some(popup) = slot.as_mut() {
                        if let Some(i) = row {
                            popup.picked = Some(Language::ALL[i]);
                        }
                        popup.done = true;
                    }
                });
                let _ = DestroyWindow(window);
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let key = VIRTUAL_KEY(wparam.0 as u16);
                match key {
                    VK_ESCAPE => {
                        POPUP.with_borrow_mut(|slot| {
                            if let Some(popup) = slot.as_mut() {
                                popup.done = true;
                            }
                        });
                        let _ = DestroyWindow(window);
                    }
                    VK_RETURN | VK_SPACE => {
                        POPUP.with_borrow_mut(|slot| {
                            if let Some(popup) = slot.as_mut() {
                                if let Some(i) = popup.hovered {
                                    popup.picked = Some(Language::ALL[i]);
                                }
                                popup.done = true;
                            }
                        });
                        let _ = DestroyWindow(window);
                    }
                    VK_UP | VK_DOWN => {
                        let len = Language::ALL.len();
                        POPUP.with_borrow_mut(|slot| {
                            if let Some(popup) = slot.as_mut() {
                                let cur = popup.hovered.unwrap_or(0);
                                popup.hovered = Some(if key == VK_UP { (cur + len - 1) % len } else { (cur + 1) % len });
                            }
                        });
                        let _ = InvalidateRect(Some(window), None, false);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_ACTIVATE if (wparam.0 & 0xffff) as u32 == WA_INACTIVE => {
                POPUP.with_borrow_mut(|slot| {
                    if let Some(popup) = slot.as_mut() {
                        popup.done = true;
                    }
                });
                let _ = DestroyWindow(window);
                LRESULT(0)
            }
            _ => DefWindowProcW(window, message, wparam, lparam),
        }
    }
}

unsafe fn activate(window: HWND, hit: Hit) {
    let mut s = settings::current();
    let before = s;
    match hit {
        Hit::Nav(tab) => {
            PANEL.with_borrow_mut(|p| {
                if let Some(p) = p.as_mut() {
                    p.tab = tab;
                    p.hovered = None;
                }
            });
            let _ = InvalidateRect(Some(window), None, false);
            return;
        }
        Hit::Filter(filter) => {
            PANEL.with_borrow_mut(|p| {
                if let Some(p) = p.as_mut() {
                    p.filter = filter;
                    p.scroll = 0.0;
                }
            });
            let _ = InvalidateRect(Some(window), None, false);
            return;
        }
        Hit::ScrollThumb => return,
        Hit::Pet(pet) => s.pet = pet,
        Hit::Size(size) => s.size = size,
        Hit::Dot => s.dot = !s.dot,
        Hit::Flat => s.flat = !s.flat,
        Hit::Language => {
            let Some(chosen) = pick_language(window, s.language) else { return };
            s.language = chosen;
        }
        Hit::Autostart => {
            if settings::toggle_autostart().is_err() {
                MessageBoxW(Some(window), &HSTRING::from(s.language.text(Text::AutostartFailed)), w!("puwpet"), MB_ICONWARNING);
            }
            PANEL.with_borrow_mut(|p| {
                if let Some(p) = p.as_mut() {
                    p.autostart = settings::autostart();
                }
            });
            let _ = InvalidateRect(Some(window), None, false);
            return;
        }
        Hit::GitHub => {
            ShellExecuteW(Some(window), w!("open"), w!("https://github.com/erikpuw/puwpet"), None, None, SW_SHOWNORMAL);
            return;
        }
        Hit::Website => {
            ShellExecuteW(Some(window), w!("open"), w!("https://erikpuw.github.io"), None, None, SW_SHOWNORMAL);
            return;
        }
        Hit::Quit => {
            let main = HWND(MAIN_WINDOW.load(Ordering::SeqCst) as *mut _);
            let _ = DestroyWindow(window);
            if !main.is_invalid() {
                let _ = PostMessageW(Some(main), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            return;
        }
        Hit::Done => {
            let _ = DestroyWindow(window);
            return;
        }
    }
    if s != before {
        if let Err(error) = settings::change(s) {
            MessageBoxW(Some(window), &HSTRING::from(error.message()), w!("puwpet"), MB_ICONWARNING);
        }
        if s.language != before.language {
            let _ = SetWindowTextW(window, &HSTRING::from(format!("puwpet - {}", s.language.text(Text::Settings))));
        }
        if s.flat != before.flat {
            PANEL.with_borrow_mut(|p| {
                if let Some(p) = p.as_mut() {
                    let _ = p.draw_pictures();
                }
            });
        }
    }
    let _ = InvalidateRect(Some(window), None, false);
}

fn cursor_xy(lparam: LPARAM) -> (f32, f32) {
    let scale = PANEL.with_borrow(|p| p.as_ref().map_or(1.0, |p| p.scale));
    let x = (lparam.0 & 0xffff) as i16 as f32 / scale;
    let y = (lparam.0 >> 16) as i16 as f32 / scale;
    (x, y)
}

extern "system" fn window_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match message {
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(window, &mut paint);
                let mut bounds = RECT::default();
                let _ = GetClientRect(window, &mut bounds);
                PANEL.with_borrow(|p| {
                    if let Some(p) = p.as_ref() {
                        let _ = p.draw_window(dc, &bounds);
                    }
                });
                let _ = EndPaint(window, &paint);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_MOUSEMOVE => {
                let (x, y) = cursor_xy(lparam);
                let (redraw, need_track) = PANEL.with_borrow_mut(|p| {
                    let Some(p) = p.as_mut() else { return (false, false) };
                    let track = !p.tracking_mouse;
                    p.tracking_mouse = true;
                    if let Some((start_y, start_scroll)) = p.drag_scroll {
                        let max = p.max_scroll();
                        if max > 0.0 {
                            let view_h = PET_VIEW_BOTTOM - PET_VIEW_TOP - 8.0;
                            let thumb_h = (view_h * (view_h / (view_h + max))).max(32.0);
                            let track_h = (view_h - thumb_h).max(1.0);
                            p.scroll = start_scroll + (y - start_y) * (max / track_h);
                            p.clamp_scroll();
                            return (true, track);
                        }
                    }
                    let hit = p.hit_test(x, y);
                    let changed = hit != p.hovered;
                    p.hovered = hit;
                    (changed, track)
                });
                if need_track {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: window,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                }
                if redraw {
                    let _ = InvalidateRect(Some(window), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let redraw = PANEL.with_borrow_mut(|p| {
                    let Some(p) = p.as_mut() else { return false };
                    p.tracking_mouse = false;
                    let changed = p.hovered.is_some();
                    p.hovered = None;
                    changed
                });
                if redraw {
                    let _ = InvalidateRect(Some(window), None, false);
                }
                LRESULT(0)
            }
            WM_SETCURSOR => {
                let clickable = PANEL.with_borrow(|p| p.as_ref().is_some_and(|p| p.hovered.is_some() || p.drag_scroll.is_some()));
                if clickable && (lparam.0 & 0xffff) as u32 == HTCLIENT {
                    SetCursor(LoadCursorW(None, IDC_HAND).ok());
                    return LRESULT(1);
                }
                DefWindowProcW(window, message, wparam, lparam)
            }
            WM_LBUTTONDOWN => {
                let (x, y) = cursor_xy(lparam);
                let hit = PANEL.with_borrow_mut(|p| {
                    let Some(p) = p.as_mut() else { return None };
                    let h = p.hit_test(x, y);
                    p.pressed = h;
                    if h == Some(Hit::ScrollThumb) {
                        p.drag_scroll = Some((y, p.scroll));
                    }
                    h
                });
                if hit == Some(Hit::ScrollThumb) {
                    SetCapture(window);
                }
                let _ = InvalidateRect(Some(window), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (x, y) = cursor_xy(lparam);
                let (was_drag, action) = PANEL.with_borrow_mut(|p| {
                    let Some(p) = p.as_mut() else { return (false, None) };
                    let drag = p.drag_scroll.take().is_some();
                    let pressed = p.pressed.take();
                    let released = p.hit_test(x, y);
                    (drag, if pressed == released { released } else { None })
                });
                if was_drag {
                    let _ = ReleaseCapture();
                }
                if let Some(hit) = action {
                    activate(window, hit);
                } else {
                    let _ = InvalidateRect(Some(window), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = (wparam.0 >> 16) as i16 as f32;
                let redraw = PANEL.with_borrow_mut(|p| {
                    let Some(p) = p.as_mut() else { return false };
                    if p.tab != Tab::Pets || p.max_scroll() <= 0.0 {
                        return false;
                    }
                    let before = p.scroll;
                    p.scroll -= (delta / 120.0) * 48.0;
                    p.clamp_scroll();
                    (p.scroll - before).abs() > 0.1
                });
                if redraw {
                    let _ = InvalidateRect(Some(window), None, false);
                }
                LRESULT(0)
            }
            WM_KEYDOWN if VIRTUAL_KEY(wparam.0 as u16) == VK_ESCAPE => {
                let _ = DestroyWindow(window);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let to = &*(lparam.0 as *const RECT);
                let _ = SetWindowPos(window, None, to.left, to.top, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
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
