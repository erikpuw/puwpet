//! Thiết lập của người dùng, lưu trong registry của riêng họ.
use crate::pet::Pet;
use crate::words::Language;
use std::path::Path;
use std::sync::Mutex;
use windows::core::{w, Error, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR};
use windows::Win32::System::Registry::*;

const KEY: PCWSTR = w!("Software\\puwpet");
const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_NAME: PCWSTR = w!("puwpet");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    pub const ALL: [Size; 3] = [Size::Small, Size::Medium, Size::Large];

    /// Điểm ảnh mỗi đơn vị khung xương ở màn hình 100%. Mức lớn nhất vẫn nhỏ gọn cạnh chuột.
    pub fn scale(self) -> f32 {
        match self {
            Size::Small => 0.54,
            Size::Medium => 0.72,
            Size::Large => 0.92,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub pet: Pet,
    pub size: Size,
    pub language: Language,
    /// Đổi mũi tên chuột thành dấu chấm.
    pub dot: bool,
    /// Tô phẳng, không đánh khối sáng tối.
    pub flat: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { pet: Pet::default(), size: Size::default(), language: Language::default(), dot: true, flat: false }
    }
}

/// Cửa sổ cài đặt ghi vào đây, con mèo đọc ra ở khung hình kế tiếp.
static CURRENT: Mutex<Option<Settings>> = Mutex::new(None);

pub fn current() -> Settings {
    CURRENT.lock().unwrap().unwrap_or_default()
}

/// Đọc thiết lập đã lưu. Chưa lưu lần nào thì dùng mặc định: mèo Xiêm, cỡ vừa.
pub fn load() {
    let saved = read(KEY).unwrap_or_else(|| Settings { language: Language::first(), ..Settings::default() });
    *CURRENT.lock().unwrap() = Some(saved);
}

pub fn change(settings: Settings) -> Result<()> {
    *CURRENT.lock().unwrap() = Some(settings);
    write(KEY, settings)
}

fn read(key: PCWSTR) -> Option<Settings> {
    let number = |name| {
        let (mut value, mut size) = (0u32, 4u32);
        let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, None, Some((&raw mut value).cast()), Some(&mut size)) };
        status.is_ok().then_some(value as usize)
    };
    // Số lạ do sửa tay thì quay về mặc định.
    Some(Settings {
        pet: Pet::ALL.get(number(w!("Pet"))?).copied().unwrap_or_default(),
        size: number(w!("Size")).and_then(|n| Size::ALL.get(n).copied()).unwrap_or_default(),
        language: number(w!("Language")).and_then(|n| Language::ALL.get(n).copied()).unwrap_or_default(),
        dot: number(w!("Dot")) != Some(0),
        flat: number(w!("Flat")).is_some_and(|n| n != 0),
    })
}

fn write(key: PCWSTR, s: Settings) -> Result<()> {
    for (name, value) in [(w!("Pet"), s.pet as u32), (w!("Size"), s.size as u32), (w!("Language"), s.language as u32), (w!("Dot"), s.dot as u32), (w!("Flat"), s.flat as u32)] {
        check(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key, name, REG_DWORD.0, Some((&raw const value).cast()), 4) })?;
    }
    Ok(())
}

fn check(status: WIN32_ERROR) -> Result<()> {
    if status.is_ok() { Ok(()) } else { Err(Error::from(status)) }
}

/// Lệnh Windows sẽ chạy khi đăng nhập, có ngoặc kép vì đường dẫn có thể chứa dấu cách.
fn startup_command(exe: &Path) -> HSTRING {
    HSTRING::from(format!("\"{}\"", exe.display()))
}

/// Lệnh chạy cùng Windows đang được lưu, dù trỏ tới bản puwpet nào.
pub fn saved_autostart() -> Option<HSTRING> {
    let mut saved = [0u16; 1024];
    let mut size = size_of_val(&saved) as u32;
    let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, Some(saved.as_mut_ptr().cast()), Some(&mut size)) };
    // Kích thước tính cả ký tự kết thúc chuỗi.
    status.is_ok().then(|| HSTRING::from_wide(&saved[..(size as usize / 2).saturating_sub(1)]))
}

/// File đã dời chỗ thì coi như chưa bật.
pub fn autostart() -> bool {
    std::env::current_exe().is_ok_and(|exe| saved_autostart() == Some(startup_command(&exe)))
}

pub fn toggle_autostart() -> Result<()> {
    if autostart() { set_autostart(None) } else { set_autostart(Some(&std::env::current_exe()?)) }
}

/// Đưa `exe` vào danh sách chạy cùng Windows, `None` thì bỏ ra.
pub fn set_autostart(exe: Option<&Path>) -> Result<()> {
    if let Some(exe) = exe {
        let command = startup_command(exe);
        let bytes = (command.len() as u32 + 1) * 2;
        return check(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, REG_SZ.0, Some(command.as_ptr().cast()), bytes) });
    }
    match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME) } {
        ERROR_FILE_NOT_FOUND => Ok(()),
        status => check(status),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luu_roi_doc_lai_dung_thiet_lap() {
        // Dùng khóa riêng để không đụng thiết lập thật.
        let key = HSTRING::from(format!("Software\\puwpet-test-{}", std::process::id()));
        let key = PCWSTR(key.as_ptr());
        assert_eq!(read(key), None, "chưa lưu thì chưa có gì");
        for pet in Pet::ALL {
            for size in Size::ALL {
                for language in Language::ALL {
                    for (dot, flat) in [(false, false), (false, true), (true, false), (true, true)] {
                        let s = Settings { pet, size, language, dot, flat };
                        write(key, s).unwrap();
                        assert_eq!(read(key), Some(s));
                    }
                }
            }
        }
        let wrong = 99u32;
        check(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key, w!("Pet"), REG_DWORD.0, Some((&raw const wrong).cast()), 4) }).unwrap();
        let read_back = read(key);
        check(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key) }).unwrap();
        assert_eq!(read_back.unwrap().pet, Pet::Siamese);
    }
}
