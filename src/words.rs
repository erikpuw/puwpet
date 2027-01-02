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
    Es,
    Pt,
    De,
    Fr,
}

#[derive(Clone, Copy, Debug)]
pub enum Text {
    NavPets,
    NavDisplay,
    NavSystem,
    Selected,
    ChoosePet,
    ChoosePetSub,
    FilterAll,
    FilterCats,
    FilterDogs,
    Dot,
    DotDesc,
    Size,
    DisplaySub,
    SystemSub,
    Language,
    LanguageDesc,
    Autostart,
    AutostartDesc,
    AutostartFailed,
    Done,
    Settings,
    Flat,
    FlatDesc,
    About,
    AboutDesc,
    Quit,
    QuitDesc,
}

impl Language {
    pub const ALL: [Self; 11] = [
        Self::Vi,
        Self::En,
        Self::Zh,
        Self::Ko,
        Self::Ja,
        Self::Th,
        Self::Ru,
        Self::Es,
        Self::Pt,
        Self::De,
        Self::Fr,
    ];

    /// Khi chưa lưu thiết lập thì theo ngôn ngữ đã chọn trong bộ cài, không có thì theo Windows.
    pub fn first() -> Self {
        let chosen = std::env::current_exe().and_then(|exe| std::fs::read_to_string(exe.with_file_name(INSTALLED_FILE)));
        chosen.ok().and_then(|code| Self::from_code(code.trim())).unwrap_or_else(Self::of_windows)
    }
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.code() == code)
    }
    pub fn code(self) -> &'static str {
        self.pick(["vi", "en", "zh", "ko", "ja", "th", "ru", "es", "pt", "de", "fr"])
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
            0x0a => Self::Es,
            0x16 => Self::Pt,
            0x07 => Self::De,
            0x0c => Self::Fr,
            _ => Self::En,
        }
    }
    fn pick(self, words: [&'static str; Self::ALL.len()]) -> &'static str {
        words[self as usize]
    }
    /// Tên theo cách người bản xứ gọi.
    pub fn name(self) -> &'static str {
        self.pick(["Tiếng Việt", "English", "简体中文", "한국어", "日本語", "ไทย", "Русский", "Español", "Português", "Deutsch", "Français"])
    }
    /// Phông chữ có sẵn của Windows cho từng loại chữ.
    pub fn font(self) -> &'static str {
        self.pick([
            "Segoe UI",
            "Segoe UI",
            "Microsoft YaHei UI",
            "Malgun Gothic",
            "Yu Gothic UI",
            "Leelawadee UI",
            "Segoe UI",
            "Segoe UI",
            "Segoe UI",
            "Segoe UI",
            "Segoe UI",
        ])
    }

    pub fn text(self, text: Text) -> &'static str {
        self.pick(match text {
            Text::NavPets => ["Thú cưng", "Pets", "宠物", "반려동물", "ペット", "สัตว์เลี้ยง", "Питомцы", "Mascotas", "Pets", "Haustiere", "Animaux"],
            Text::NavDisplay => ["Hiển thị", "Display", "显示", "화면", "表示", "การแสดงผล", "Экран", "Pantalla", "Exibição", "Anzeige", "Affichage"],
            Text::NavSystem => ["Hệ thống", "System", "系统", "시스템", "システム", "ระบบ", "Система", "Sistema", "Sistema", "System", "Système"],
            Text::Selected => ["Đang chọn", "Selected", "当前选择", "선택됨", "選択中", "กำลังเลือก", "Выбрано", "Seleccionado", "Selecionado", "Ausgewählt", "Sélectionné"],
            Text::ChoosePet => [
                "Chọn thú cưng",
                "Choose your pet",
                "选择宠物",
                "반려동물 고르기",
                "ペットを選ぶ",
                "เลือกสัตว์เลี้ยง",
                "Выберите питомца",
                "Elige tu mascota",
                "Escolha seu pet",
                "Haustier wählen",
                "Choisissez votre animal",
            ],
            Text::ChoosePetSub => [
                "Chạm vào một bé để đổi ngay trên màn hình",
                "Pick a pet to switch immediately on your desktop",
                "点击即可在桌面上立即切换",
                "원하는 반려동물을 누르면 바로 바뀝니다",
                "クリックするとデスクトップ上で切り替わります",
                "คลิกเพื่อเปลี่ยนตัวบนเดสก์ท็อปได้ทันที",
                "Нажмите на питомца, чтобы сразу переключить его",
                "Toca una mascota para cambiarla al instante",
                "Clique em um pet para trocar na hora",
                "Anklicken, um sofort zu wechseln",
                "Cliquez pour changer tout de suite",
            ],
            Text::FilterAll => ["Tất cả", "All", "全部", "전체", "すべて", "ทั้งหมด", "Все", "Todos", "Todos", "Alle", "Tous"],
            Text::FilterCats => ["Mèo", "Cats", "猫", "고양이", "猫", "แมว", "Коты", "Gatos", "Gatos", "Katzen", "Chats"],
            Text::FilterDogs => ["Chó", "Dogs", "狗", "강아지", "犬", "หมา", "Собаки", "Perros", "Cães", "Hunde", "Chiens"],
            Text::Dot => [
                "Đổi chuột thành dấu chấm",
                "Turn the pointer into a dot",
                "将鼠标指针变成圆点",
                "마우스 포인터를 점으로 바꾸기",
                "マウスポインターを点にする",
                "เปลี่ยนตัวชี้เมาส์เป็นจุด",
                "Превратить указатель в точку",
                "Convertir el puntero en punto",
                "Transformar cursor em ponto",
                "Mauszeiger als Punkt",
                "Curseur en point",
            ],
            Text::DotDesc => [
                "Thay mũi tên chuột bằng chấm tròn gọn gàng khi bé chạy theo",
                "Replace the arrow cursor with a clean dot while the pet follows",
                "宠物跟随鼠标时用小圆点代替箭头",
                "화살표 커서를 깔끔한 점으로 바꿉니다",
                "矢印カーソルを小さな点に置き換えます",
                "เปลี่ยนลูกศรเมาส์เป็นจุดเล็กๆ ขณะสัตว์เลี้ยงวิ่งตาม",
                "Заменить стрелку курсора на аккуратную точку",
                "Reemplaza la flecha del ratón por un punto limpio",
                "Substitui a seta do mouse por um ponto discreto",
                "Ersetzt den Mauspfeil durch einen kleinen Punkt",
                "Remplace la flèche par un petit point discret",
            ],
            Text::Size => ["Kích thước", "Size", "大小", "크기", "大きさ", "ขนาด", "Размер", "Tamaño", "Tamanho", "Größe", "Taille"],
            Text::DisplaySub => [
                "Điều chỉnh con trỏ chuột và cách tô màu thú cưng",
                "Adjust the mouse pointer and pet shading style",
                "调整鼠标指针和宠物着色方式",
                "마우스 포인터와 채색 방식을 설정합니다",
                "マウスポインターと陰影表示を調整します",
                "ปรับตัวชี้เมาส์และรูปแบบการลงสี",
                "Настройка указателя мыши и освещения",
                "Ajusta el puntero y el estilo de sombreado",
                "Ajuste o cursor e o estilo de sombreamento",
                "Mauszeiger und Schattierung anpassen",
                "Régler le curseur et le rendu",
            ],
            Text::SystemSub => [
                "Thiết lập ngôn ngữ và khởi động cùng máy",
                "Language and Windows startup preferences",
                "语言与开机启动设置",
                "언어 및 시작 프로그램 설정",
                "言語と起動設定",
                "ภาษาและการเริ่มพร้อม Windows",
                "Язык интерфейса и автозапуск",
                "Idioma e inicio con Windows",
                "Idioma e inicialização com o Windows",
                "Sprache und Windows-Autostart",
                "Langue et démarrage avec Windows",
            ],
            Text::Language => ["Ngôn ngữ", "Language", "语言", "언어", "言語", "ภาษา", "Язык", "Idioma", "Idioma", "Sprache", "Langue"],
            Text::LanguageDesc => [
                "Đổi toàn bộ chữ trong cửa sổ cài đặt và lời kêu của thú cưng",
                "Change all text in settings and the pet sound bubble",
                "切换设置界面与宠物叫声的语言",
                "설정 창과 울음소리 언어를 변경합니다",
                "設定画面と鳴き声の言語を切り替えます",
                "เปลี่ยนภาษาของหน้าตั้งค่าและเสียงร้อง",
                "Меняет язык настроек и реплик питомца",
                "Cambia el idioma de los ajustes y los sonidos",
                "Muda o idioma das opções e dos sons do pet",
                "Ändert Sprache der Einstellungen und Laute",
                "Change la langue des réglages et des cris",
            ],
            Text::Autostart => [
                "Chạy cùng Windows",
                "Start with Windows",
                "开机时启动",
                "Windows 시작 시 실행",
                "Windows 起動時に実行",
                "เปิดพร้อม Windows",
                "Запускать с Windows",
                "Iniciar con Windows",
                "Iniciar com o Windows",
                "Mit Windows starten",
                "Démarrer avec Windows",
            ],
            Text::AutostartDesc => [
                "Tự mở puwpet mỗi khi bạn đăng nhập vào Windows",
                "Automatically launch puwpet when you sign in to Windows",
                "登录 Windows 时自动打开 puwpet",
                "Windows에 로그인하면 puwpet를 자동으로 엽니다",
                "Windows にサインインしたときに自動で起動します",
                "เปิด puwpet อัตโนมัติเมื่อเข้าสู่ระบบ Windows",
                "Автоматически запускать puwpet при входе в Windows",
                "Abre puwpet automáticamente al iniciar sesión",
                "Abre o puwpet automaticamente ao entrar no Windows",
                "Startet puwpet automatisch bei der Anmeldung",
                "Lance puwpet automatiquement à l'ouverture",
            ],
            Text::AutostartFailed => [
                "Windows không cho đổi mục chạy cùng máy.",
                "Windows did not allow this startup change.",
                "Windows 不允许更改开机启动设置。",
                "Windows에서 시작 설정을 변경할 수 없습니다.",
                "Windows が起動設定の変更を許可しませんでした。",
                "Windows ไม่อนุญาตให้เปลี่ยนการตั้งค่านี้",
                "Windows не разрешила это изменение при запуске.",
                "Windows no permitió cambiar el inicio automático.",
                "O Windows não permitiu alterar a inicialização.",
                "Windows hat diese Autostart-Änderung blockiert.",
                "Windows n'a pas autorisé ce changement au démarrage.",
            ],
            Text::Done => ["Xong", "Done", "完成", "완료", "完了", "เสร็จสิ้น", "Готово", "Listo", "Concluir", "Fertig", "Terminé"],
            Text::Settings => ["Cài đặt", "Settings", "设置", "설정", "設定", "การตั้งค่า", "Настройки", "Ajustes", "Configurações", "Einstellungen", "Paramètres"],
            Text::Flat => [
                "Tô phẳng",
                "Flat shading",
                "平面上色",
                "평면 채색",
                "フラット表示",
                "ลงสีแบบแบน",
                "Плоское освещение",
                "Sombreado plano",
                "Cores planas",
                "Flache Schattierung",
                "Rendu plat",
            ],
            Text::FlatDesc => [
                "Tắt đánh khối sáng tối để màu sắc đơn giản và nhẹ máy hơn",
                "Turn off 3D light shading for a simpler, lighter look",
                "关闭明暗立体光影，外观更简洁轻量",
                "입체 명암을 끄고 단순하고 가볍게 표시합니다",
                "陰影をオフにして軽くシンプルな見た目にします",
                "ปิดแสงเงาเพื่อให้ภาพเรียบง่ายและเบาเครื่องขึ้น",
                "Отключить тени для более простого и лёгкого вида",
                "Desactiva las sombras 3D para un estilo más ligero",
                "Desativa sombras 3D para um visual mais leve",
                "Schaltet 3D-Schatten für einen schlichten Look aus",
                "Désactive les ombres 3D pour un rendu plus léger",
            ],
            Text::About => ["Giới thiệu", "About", "关于", "정보", "情報", "เกี่ยวกับ", "О приложении", "Acerca de", "Sobre", "Über", "À propos"],
            Text::AboutDesc => [
                "Thú cưng 3D nhỏ gọn chạy theo con trỏ chuột trên desktop Windows",
                "A tiny 3D desktop pet that chases your mouse on Windows",
                "追着鼠标跑的 Windows 桌面 3D 宠物",
                "Windows 바탕화면에서 마우스를 따라다니는 3D 펫",
                "マウスを追いかける Windows 用 3D デスクトップペット",
                "สัตว์เลี้ยง 3D ตัวเล็กวิ่งตามเมาส์บน Windows",
                "Небольшой 3D-питомец для Windows, бегающий за курсором",
                "Pequeña mascota 3D que persigue tu cursor en Windows",
                "Um pet 3D que persegue o cursor no Windows",
                "Ein kleines 3D-Haustier, das dem Mauszeiger folgt",
                "Un petit animal 3D qui suit votre curseur sur Windows",
            ],
            Text::Quit => ["Thoát", "Quit", "退出", "종료", "終了", "ออก", "Выход", "Salir", "Sair", "Beenden", "Quitter"],
            Text::QuitDesc => [
                "Đóng ứng dụng và tắt thú cưng khỏi màn hình",
                "Close the app and hide the pet from your desktop",
                "关闭应用并移除桌面上的宠物",
                "앱을 닫고 바탕화면에서 반려동물을 끕니다",
                "アプリを閉じてデスクトップからペットを消します",
                "ปิดแอปและซ่อนสัตว์เลี้ยงออกจากหน้าจอ",
                "Закрыть приложение и убрать питомца с экрана",
                "Cierra la aplicación y oculta la mascota",
                "Fecha o app e remove o pet da tela",
                "Beendet die App und blendet das Haustier aus",
                "Ferme l'application et masque l'animal",
            ],
        })
    }
    pub fn pet(self, pet: Pet) -> &'static str {
        self.pick(match pet {
            Pet::Siamese => ["Mèo Xiêm", "Siamese", "暹罗猫", "샴고양이", "シャム猫", "แมววิเชียรมาศ", "Сиамский кот", "Siamés", "Siamês", "Siamkatze", "Siamois"],
            Pet::Black => ["Mèo đen", "Black cat", "黑猫", "검은 고양이", "黒猫", "แมวดำ", "Черный кот", "Gato negro", "Gato preto", "Schwarze Katze", "Chat noir"],
            Pet::Orange => ["Mèo cam", "Orange tabby", "橘猫", "치즈 고양이", "茶トラ", "แมวส้ม", "Рыжий полосатый кот", "Gato naranja", "Gato laranja", "Rote Katze", "Chat roux"],
            Pet::Tuxedo => ["Mèo bò sữa", "Tuxedo", "奶牛猫", "턱시도 고양이", "タキシード猫", "แมวทักซิโด้", "Кот в смокинге", "Gato esmoquin", "Gato frajola", "Tuxedo-Katze", "Chat tuxedo"],
            Pet::Corgi => ["Chó Corgi", "Corgi", "柯基犬", "웰시코기", "コーギー", "คอร์กี้", "Корги", "Corgi", "Corgi", "Corgi", "Corgi"],
            Pet::Husky => ["Chó Husky", "Husky", "哈士奇", "허스키", "ハスキー", "ฮัสกี้", "Хаски", "Husky", "Husky", "Husky", "Husky"],
        })
    }
    /// Tiếng mèo kêu, chó sủa theo cách từng nước viết.
    pub fn voice(self, dog: bool) -> &'static str {
        self.pick(if dog {
            ["gâu~", "woof~", "汪汪~", "멍멍~", "ワンワン~", "โฮ่ง~", "гав~", "guau~", "au au~", "wuff~", "ouaf~"]
        } else {
            ["meo~", "meow~", "喵~", "야옹~", "ニャー~", "เหมียว~", "мяу~", "miau~", "miau~", "miau~", "miaou~"]
        })
    }
    /// Tiếng mèo rừ khi được vuốt.
    pub fn purr(self) -> &'static str {
        self.pick(["rừ rừ~", "purr~", "呼噜~", "골골~", "ゴロゴロ~", "ครืดๆ~", "мурр~", "rrr~", "ronrom~", "schnurr~", "ronron~"])
    }
    pub fn size(self, size: Size) -> &'static str {
        self.pick(match size {
            Size::Small => ["Nhỏ", "Small", "小", "작게", "小", "เล็ก", "Маленький", "Pequeño", "Pequeno", "Klein", "Petit"],
            Size::Medium => ["Vừa", "Medium", "中", "보통", "中", "กลาง", "Средний", "Mediano", "Médio", "Mittel", "Moyen"],
            Size::Large => ["Lớn", "Large", "大", "크게", "大", "ใหญ่", "Большой", "Grande", "Grande", "Groß", "Grand"],
        })
    }
}
