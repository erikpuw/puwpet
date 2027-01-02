use puwpet::words::Language;

pub type Words = [&'static str; Language::ALL.len()];

pub fn pick(language: Language, words: Words) -> &'static str {
    words[language as usize]
}

pub const ABOUT: Words = [
    "Trình cài đặt thú cưng chạy theo chuột cho Windows",
    "Installer for a desktop pet that chases your mouse",
    "追着鼠标跑的 Windows 桌面宠物安装程序",
    "마우스를 따라다니는 Windows용 데스크톱 펫 설치 프로그램",
    "マウスを追いかけるデスクトップペットのインストーラー",
    "ตัวติดตั้งสัตว์เลี้ยงวิ่งตามเมาส์สำหรับ Windows",
    "Установщик настольного питомца, который бегает за курсором",
];
pub const UNINSTALL_TITLE: Words = [
    "Gỡ cài đặt puwpet khỏi máy tính này",
    "Uninstall puwpet from this computer",
    "从此电脑卸载 puwpet",
    "이 컴퓨터에서 puwpet 제거",
    "このパソコンから puwpet をアンインストール",
    "ถอนการติดตั้ง puwpet ออกจากคอมพิวเตอร์นี้",
    "Удалить puwpet с этого компьютера",
];
pub const INSTALL_DIR: Words = [
    "Thư mục cài đặt",
    "Installation folder",
    "安装文件夹",
    "설치 폴더",
    "インストール先フォルダー",
    "โฟลเดอร์ติดตั้ง",
    "Папка установки",
];
pub const FOLDER: Words = [
    "Thư mục",
    "Folder",
    "文件夹",
    "폴더",
    "フォルダー",
    "โฟลเดอร์",
    "Папка",
];
pub const BROWSE: Words = [
    "Chọn thư mục…",
    "Browse…",
    "浏览…",
    "찾아보기…",
    "参照…",
    "เลือกโฟลเดอร์…",
    "Обзор…",
];
pub const PICK_DIR: Words = [
    "Chọn thư mục cài đặt puwpet",
    "Choose puwpet installation folder",
    "选择 puwpet 安装文件夹",
    "puwpet 설치 폴더 선택",
    "puwpet のインストール先フォルダーを選択",
    "เลือกโฟลเดอร์ติดตั้ง puwpet",
    "Выберите папку для установки puwpet",
];
pub const START_WITH_WINDOWS: Words = [
    "Khởi động cùng Windows",
    "Start with Windows",
    "随 Windows 启动",
    "Windows 시작 시 실행",
    "Windows と同時に起動",
    "เริ่มพร้อม Windows",
    "Запускать вместе с Windows",
];
pub const START_MENU: Words = [
    "Tạo lối tắt trong Start Menu",
    "Create Start Menu shortcut",
    "创建开始菜单快捷方式",
    "시작 메뉴에 바로 가기 만들기",
    "スタートメニューにショートカットを作成",
    "สร้างทางลัดในเมนูเริ่ม",
    "Создать ярлык в меню «Пуск»",
];
pub const DESKTOP: Words = [
    "Tạo lối tắt ngoài Desktop",
    "Create Desktop shortcut",
    "创建桌面快捷方式",
    "바탕 화면에 바로 가기 만들기",
    "デスクトップにショートカットを作成",
    "สร้างทางลัดบนเดสก์ท็อป",
    "Создать ярлык на рабочем столе",
];
pub const LAUNCH: Words = [
    "Mở puwpet sau khi cài xong",
    "Launch puwpet after installation",
    "安装完成后打开 puwpet",
    "설치 후 puwpet 실행",
    "インストール後に puwpet を起動",
    "เปิด puwpet หลังติดตั้งเสร็จ",
    "Запустить puwpet после установки",
];
pub const CHANGES: Words = [
    "Quyền & thay đổi trên máy",
    "Permissions & system changes",
    "权限与系统更改",
    "권한 및 시스템 변경 사항",
    "権限とシステムへの変更",
    "สิทธิ์และการเปลี่ยนแปลงในเครื่อง",
    "Права и изменения в системе",
];
pub const UAC_GRANTED: Words = [
    "• Quyền quản trị (UAC): Đã cấp",
    "• Administrator (UAC): Granted",
    "• 管理员权限 (UAC)：已授予",
    "• 관리자 권한(UAC): 허용됨",
    "• 管理者権限 (UAC): 許可済み",
    "• สิทธิ์ผู้ดูแล (UAC): ได้รับแล้ว",
    "• Права администратора (UAC): Предоставлены",
];
pub const UAC_ASKS: Words = [
    "• Quyền quản trị (UAC): Sẽ hỏi khi bấm để ghi vào thư mục hệ thống",
    "• Administrator (UAC): Will prompt to write the system folder",
    "• 管理员权限 (UAC)：写入系统文件夹时会询问",
    "• 관리자 권한(UAC): 시스템 폴더에 쓸 때 확인합니다",
    "• 管理者権限 (UAC): システムフォルダーに書き込むときに確認します",
    "• สิทธิ์ผู้ดูแล (UAC): จะถามเมื่อต้องเขียนลงโฟลเดอร์ระบบ",
    "• Права администратора (UAC): Будут запрошены при записи в системную папку",
];
pub const UAC_NOT_NEEDED: Words = [
    "• Quyền quản trị (UAC): Không cần (cài trong thư mục người dùng)",
    "• Administrator (UAC): Not required (user folder install)",
    "• 管理员权限 (UAC)：不需要（安装在用户文件夹）",
    "• 관리자 권한(UAC): 필요 없음(사용자 폴더에 설치)",
    "• 管理者権限 (UAC): 不要 (ユーザーフォルダーにインストール)",
    "• สิทธิ์ผู้ดูแล (UAC): ไม่ต้องใช้ (ติดตั้งในโฟลเดอร์ผู้ใช้)",
    "• Права администратора (UAC): Не требуются (установка в папку пользователя)",
];
pub const ADDS_STARTUP: Words = [
    "• Thêm puwpet vào danh sách khởi động của Windows (không cần UAC)",
    "• Adds puwpet to Windows startup (no UAC needed)",
    "• 将 puwpet 添加到 Windows 启动项（无需 UAC）",
    "• puwpet를 Windows 시작 프로그램에 추가합니다(UAC 불필요)",
    "• puwpet を Windows のスタートアップに追加します (UAC 不要)",
    "• เพิ่ม puwpet ในรายการเริ่มพร้อม Windows (ไม่ต้องใช้ UAC)",
    "• Добавляет puwpet в автозагрузку Windows (UAC не требуется)",
];
pub const NO_STARTUP: Words = [
    "• Không tự khởi động cùng Windows",
    "• puwpet will not start with Windows",
    "• 不随 Windows 启动",
    "• Windows 시작 시 실행하지 않습니다",
    "• Windows と同時には起動しません",
    "• ไม่เริ่มพร้อม Windows",
    "• Не запускается автоматически вместе с Windows",
];
pub const REGISTERS: Words = [
    "• Đăng ký gỡ cài đặt trong Windows Settings -> Apps",
    "• Registers uninstall entry in Windows Settings -> Apps",
    "• 在 Windows 设置 -> 应用中登记卸载项",
    "• Windows 설정 -> 앱에 제거 항목을 등록합니다",
    "• Windows の設定 -> アプリにアンインストール項目を登録します",
    "• ลงทะเบียนรายการถอนการติดตั้งใน Windows Settings -> Apps",
    "• Регистрирует удаление в Параметры Windows -> Приложения",
];
pub const REMOVES: Words = [
    "• Tắt puwpet, xoá mục khởi động, lối tắt và mục Settings -> Apps",
    "• Stops puwpet, removes startup entry, shortcuts and Settings -> Apps entry",
    "• 关闭 puwpet，删除启动项、快捷方式和设置 -> 应用中的条目",
    "• puwpet를 종료하고 시작 항목, 바로 가기, 설정 -> 앱 항목을 삭제합니다",
    "• puwpet を終了し、スタートアップ、ショートカット、アプリ一覧の項目を削除します",
    "• ปิด puwpet ลบรายการเริ่มต้น ทางลัด และรายการใน Settings -> Apps",
    "• Закрывает puwpet, удаляет автозагрузку, ярлыки и запись в Параметры -> Приложения",
];
pub const KEEPS: Words = [
    "• Giữ nguyên thú cưng, kích thước và ngôn ngữ đã chọn",
    "• Keeps the pet, size and language you picked",
    "• 保留你选择的宠物、大小和语言",
    "• 선택한 반려동물, 크기, 언어는 그대로 둡니다",
    "• 選んだペット、大きさ、言語は残します",
    "• เก็บสัตว์เลี้ยง ขนาด และภาษาที่เลือกไว้",
    "• Сохраняет выбранного питомца, размер и язык",
];
pub const UNSIGNED: Words = [
    "Bản cài đặt chưa có chữ ký số (Unsigned)",
    "Unsigned installer build",
    "安装程序未经数字签名",
    "디지털 서명이 없는 설치 파일",
    "デジタル署名のないインストーラー",
    "ตัวติดตั้งไม่มีลายเซ็นดิจิทัล",
    "Установщик без цифровой подписи (Unsigned)",
];
pub const INSTALL: Words = ["Cài đặt", "Install", "安装", "설치", "インストール", "ติดตั้ง", "Установить"];
pub const UNINSTALL: Words = [
    "Gỡ cài đặt",
    "Uninstall",
    "卸载",
    "제거",
    "アンインストール",
    "ถอนการติดตั้ง",
    "Удалить",
];
pub const CLOSE: Words = ["Đóng", "Cancel", "取消", "취소", "キャンセル", "ยกเลิก", "Отмена"];
pub const FINISH: Words = ["Hoàn tất", "Finish", "完成", "마침", "完了", "เสร็จสิ้น", "Готово"];
pub const INSTALLING: Words = [
    "Đang cài đặt…",
    "Installing…",
    "正在安装…",
    "설치 중…",
    "インストール中…",
    "กำลังติดตั้ง…",
    "Установка…",
];
pub const UNINSTALLING: Words = [
    "Đang gỡ…",
    "Uninstalling…",
    "正在卸载…",
    "제거 중…",
    "アンインストール中…",
    "กำลังถอน…",
    "Удаление…",
];
pub const INSTALL_WAIT: Words = [
    "Đang cài đặt puwpet, vui lòng chờ…",
    "Installing puwpet, please wait…",
    "正在安装 puwpet，请稍候…",
    "puwpet를 설치하고 있습니다. 잠시 기다려 주세요…",
    "puwpet をインストールしています。お待ちください…",
    "กำลังติดตั้ง puwpet โปรดรอสักครู่…",
    "Установка puwpet, пожалуйста, подождите…",
];
pub const UNINSTALL_WAIT: Words = [
    "Đang gỡ cài đặt puwpet, vui lòng chờ…",
    "Uninstalling puwpet, please wait…",
    "正在卸载 puwpet，请稍候…",
    "puwpet를 제거하고 있습니다. 잠시 기다려 주세요…",
    "puwpet をアンインストールしています。お待ちください…",
    "กำลังถอนการติดตั้ง puwpet โปรดรอสักครู่…",
    "Удаление puwpet, пожалуйста, подождите…",
];
pub const INSTALLED: Words = [
    "Đã cài đặt thành công {app} tại {}",
    "{app} installed to {}",
    "{app} 已安装到 {}",
    "{app} 설치 완료: {}",
    "{app} を {} にインストールしました",
    "ติดตั้ง {app} ที่ {} แล้ว",
    "{app} успешно установлен в {}",
];
pub const UNINSTALLED: Words = [
    "Đã gỡ cài đặt puwpet khỏi máy.",
    "puwpet has been uninstalled.",
    "puwpet 已卸载。",
    "puwpet를 제거했습니다.",
    "puwpet をアンインストールしました。",
    "ถอนการติดตั้ง puwpet แล้ว",
    "puwpet удалён с компьютера.",
];
pub const UAC_REFUSED: Words = [
    "Đã huỷ xin quyền quản trị (UAC): {}",
    "UAC elevation cancelled: {}",
    "已取消管理员权限请求 (UAC)：{}",
    "관리자 권한 요청이 취소되었습니다(UAC): {}",
    "管理者権限の要求がキャンセルされました (UAC): {}",
    "ยกเลิกการขอสิทธิ์ผู้ดูแล (UAC): {}",
    "Запрос прав администратора (UAC) отменён: {}",
];
