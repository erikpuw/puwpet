//! Các ngôn ngữ của ứng dụng.
use crate::pet::Pet;
use crate::settings::Size;
use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// Bộ cài ghi ngôn ngữ đã chọn vào file này, nằm cạnh file chạy.
pub const INSTALLED_FILE: &str = "language.txt";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Vi,
    En,
    Zh,
    Ko,
    Ja,
    Th,
    Ru,
}

#[derive(Clone, Copy, Debug)]
pub enum Text {
    ChoosePet,
    Dot,
    Size,
    Language,
    Autostart,
    AutostartFailed,
    Done,
    Settings,
    Flat,
    About,
    Quit,
}

impl Language {
    pub const ALL: [Self; 7] = [Self::Vi, Self::En, Self::Zh, Self::Ko, Self::Ja, Self::Th, Self::Ru];

    /// Khi chưa lưu thiết lập thì theo ngôn ngữ đã chọn trong bộ cài, không có thì theo Windows.
    pub fn first() -> Self {
        let chosen = std::env::current_exe().and_then(|exe| std::fs::read_to_string(exe.with_file_name(INSTALLED_FILE)));
        chosen.ok().and_then(|code| Self::from_code(code.trim())).unwrap_or_else(Self::of_windows)
    }
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.code() == code)
    }
    pub fn code(self) -> &'static str {
        self.pick(["vi", "en", "zh", "ko", "ja", "th", "ru"])
    }
    /// Windows dùng ngôn ngữ ngoài danh sách này thì dùng tiếng Anh.
    fn of_windows() -> Self {
        match unsafe { GetUserDefaultUILanguage() } & 0x3ff {
            0x2a => Self::Vi,
            0x04 => Self::Zh,
            0x12 => Self::Ko,
            0x11 => Self::Ja,
            0x1e => Self::Th,
            0x19 => Self::Ru,
            _ => Self::En,
        }
    }
    fn pick(self, words: [&'static str; Self::ALL.len()]) -> &'static str {
        words[self as usize]
    }
    /// Tên theo cách người bản xứ gọi.
    pub fn name(self) -> &'static str {
        self.pick(["Tiếng Việt", "English", "简体中文", "한국어", "日本語", "ไทย", "Русский"])
    }
    /// Phông chữ có sẵn của Windows cho từng loại chữ.
    pub fn font(self) -> &'static str {
        self.pick(["Segoe UI", "Segoe UI", "Microsoft YaHei UI", "Malgun Gothic", "Yu Gothic UI", "Leelawadee UI", "Segoe UI"])
    }

    pub fn text(self, text: Text) -> &'static str {
        self.pick(match text {
            Text::ChoosePet => ["Chọn thú cưng", "Choose your pet", "选择宠物", "반려동물 고르기", "ペットを選ぶ", "เลือกสัตว์เลี้ยง", "Выберите питомца"],
            Text::Dot => ["Đổi chuột thành dấu chấm", "Turn the pointer into a dot", "将鼠标指针变成圆点", "마우스 포인터를 점으로 바꾸기", "マウスポインターを点にする", "เปลี่ยนตัวชี้เมาส์เป็นจุด", "Превратить указатель в точку"],
            Text::Size => ["Kích thước", "Size", "大小", "크기", "大きさ", "ขนาด", "Размер"],
            Text::Language => ["Ngôn ngữ", "Language", "语言", "언어", "言語", "ภาษา", "Язык"],
            Text::Autostart => ["Chạy cùng Windows", "Start with Windows", "开机时启动", "Windows 시작 시 실행", "Windows 起動時に実行", "เปิดพร้อม Windows", "Запускать с Windows"],
            Text::AutostartFailed => [
                "Windows không cho đổi mục chạy cùng máy.",
                "Windows did not allow this startup change.",
                "Windows 不允许更改开机启动设置。",
                "Windows에서 시작 설정을 변경할 수 없습니다.",
                "Windows が起動設定の変更を許可しませんでした。",
                "Windows ไม่อนุญาตให้เปลี่ยนการตั้งค่านี้",
                "Windows не разрешила это изменение при запуске.",
            ],
            Text::Done => ["Xong", "Done", "完成", "완료", "完了", "เสร็จสิ้น", "Готово"],
            Text::Settings => ["Cài đặt", "Settings", "设置", "설정", "設定", "การตั้งค่า", "Настройки"],
            Text::Flat => ["Tô phẳng", "Flat shading", "平面上色", "평면 채색", "フラット表示", "ลงสีแบบแบน", "Плоское освещение"],
            Text::About => ["Giới thiệu", "About", "关于", "정보", "情報", "เกี่ยวกับ", "О приложении"],
            Text::Quit => ["Thoát", "Quit", "退出", "종료", "終了", "ออก", "Выход"],
        })
    }
    pub fn pet(self, pet: Pet) -> &'static str {
        self.pick(match pet {
            Pet::Siamese => ["Mèo Xiêm", "Siamese", "暹罗猫", "샴고양이", "シャム猫", "แมววิเชียรมาศ", "Сиамский кот"],
            Pet::Black => ["Mèo đen", "Black cat", "黑猫", "검은 고양이", "黒猫", "แมวดำ", "Черный кот"],
            Pet::Orange => ["Mèo cam", "Orange tabby", "橘猫", "치즈 고양이", "茶トラ", "แมวส้ม", "Рыжий полосатый кот"],
            Pet::Tuxedo => ["Mèo bò sữa", "Tuxedo", "奶牛猫", "턱시도 고양이", "タキシード猫", "แมวทักซิโด้", "Кот в смокинге"],
            Pet::Corgi => ["Chó Corgi", "Corgi", "柯基犬", "웰시코기", "コーギー", "คอร์กี้", "Корги"],
            Pet::Husky => ["Chó Husky", "Husky", "哈士奇", "허스키", "ハスキー", "ฮัสกี้", "Хаски"],
        })
    }
    /// Tiếng mèo kêu, chó sủa theo cách từng nước viết.
    pub fn voice(self, dog: bool) -> &'static str {
        self.pick(if dog {
            ["gâu~", "woof~", "汪汪~", "멍멍~", "ワンワン~", "โฮ่ง~", "гав~"]
        } else {
            ["meo~", "meow~", "喵~", "야옹~", "ニャー~", "เหมียว~", "мяу~"]
        })
    }
    /// Tiếng mèo rừ khi được vuốt.
    pub fn purr(self) -> &'static str {
        self.pick(["rừ rừ~", "purr~", "呼噜~", "골골~", "ゴロゴロ~", "ครืดๆ~", "мурр~"])
    }
    pub fn size(self, size: Size) -> &'static str {
        self.pick(match size {
            Size::Small => ["Nhỏ", "Small", "小", "작게", "小", "เล็ก", "Маленький"],
            Size::Medium => ["Vừa", "Medium", "中", "보통", "中", "กลาง", "Средний"],
            Size::Large => ["Lớn", "Large", "大", "크게", "大", "ใหญ่", "Большой"],
        })
    }
}
