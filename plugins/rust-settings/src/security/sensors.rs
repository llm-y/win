//! "Camera & microphone": which programs used them and the location, as Windows recorded it, and what that record cannot show.
use super::{defender::blocked_text, *};
use winy_common::sensors::{self, Kind, Use};

const SHOWN: usize = 15;

fn device(k: Kind) -> &'static str {
    match k {
        Kind::Camera => t!("Камера", "Camera", ja: "カメラ", pt: "Câmera", zh: "摄像头", es: "Cámara", de: "Kamera", fr: "Caméra", tr: "Kamera", tw: "攝影機", ko: "카메라", uk: "Камера"),
        Kind::Mic => t!("Микрофон", "Microphone", ja: "マイク", pt: "Microfone", zh: "麦克风", es: "Micrófono", de: "Mikrofon", fr: "Microphone", tr: "Mikrofon", tw: "麥克風", ko: "마이크", uk: "Мікрофон"),
        Kind::Location => t!("Местоположение", "Location", ja: "位置情報", pt: "Localização", zh: "位置", es: "Ubicación", de: "Standort", fr: "Localisation", tr: "Konum", tw: "位置", ko: "위치", uk: "Розташування"),
    }
}

fn state(u: &Use) -> String {
    if u.live {
        t!("Сейчас", "In use now", ja: "使用中", pt: "Em uso agora", zh: "正在使用", es: "En uso ahora", de: "Gerade aktiv", fr: "En cours d’utilisation", tr: "Şu anda kullanılıyor", tw: "使用中", ko: "지금 사용 중", uk: "Зараз").into()
    } else {
        u.when()
    }
}

/// The card's second line.
pub(super) fn summary() -> String {
    let live: Vec<String> = [Kind::Camera, Kind::Mic].into_iter().flat_map(sensors::uses).filter(|u| u.live).map(|u| format!("{}: {}", device(u.kind), u.name)).collect();
    if live.is_empty() {
        t!("Какие программы их использовали.", "See which programs used them.", ja: "使用したプログラムを確認します。", pt: "Veja quais programas os usaram.", zh: "查看哪些程序使用过它们。", es: "Mira qué programas los usaron.", de: "Sehen, welche Programme sie benutzt haben.", fr: "Voir quels programmes les ont utilisés.", tr: "Hangi programların kullandığını görün.", tw: "查看哪些程式使用過。", ko: "어떤 프로그램이 사용했는지 확인합니다.", uk: "Які програми їх використовували.").into()
    } else {
        live.join(", ")
    }
}

fn warn() -> Option<bool> {
    Some(sensors::warn_on())
}

pub(crate) fn sensor_warn() {
    if !sensors::set_warn(!sensors::warn_on()) {
        note(blocked_text());
    }
}

pub(super) fn not_shown() -> &'static str {
    t!("Чего здесь не видно", "What this list cannot show", ja: "この一覧で分からないこと", pt: "O que esta lista não mostra", zh: "此列表无法显示的内容", es: "Lo que esta lista no muestra", de: "Was diese Liste nicht zeigt", fr: "Ce que cette liste ne montre pas", tr: "Bu listenin gösteremedikleri", tw: "此清單無法顯示的內容", ko: "이 목록이 보여 줄 수 없는 것", uk: "Чого тут не видно")
}

pub(super) fn rows() -> Vec<Row> {
    let mut out = vec![Row::Switch(t!("Предупреждать, когда программа включает камеру или микрофон впервые", "Warn when a program uses the camera or microphone for the first time", ja: "プログラムが初めてカメラやマイクを使うときに通知", pt: "Avisar quando um programa usar a câmera ou o microfone pela primeira vez", zh: "程序首次使用摄像头或麦克风时提醒", es: "Avisar cuando un programa use la cámara o el micrófono por primera vez", de: "Warnen, wenn ein Programm Kamera oder Mikrofon zum ersten Mal benutzt", fr: "Avertir quand un programme utilise la caméra ou le micro pour la première fois", tr: "Bir program kamerayı veya mikrofonu ilk kez kullandığında uyar", tw: "程式首次使用攝影機或麥克風時提醒", ko: "프로그램이 카메라나 마이크를 처음 사용할 때 알림", uk: "Попереджати, коли програма вмикає камеру чи мікрофон уперше").into(), warn, Op::SensorWarn)];
    if !crate::rows::topbar_installed() {
        out.push(uploads::needs_bar());
    }
    for kind in Kind::ALL {
        out.push(Row::Header(device(kind).into()));
        let list = sensors::uses(kind);
        if list.is_empty() {
            out.push(Row::Info(t!("Записей нет", "No record", ja: "記録はありません", pt: "Nenhum registro", zh: "没有记录", es: "Sin registros", de: "Keine Einträge", fr: "Aucun enregistrement", tr: "Kayıt yok", tw: "沒有記錄", ko: "기록 없음", uk: "Записів немає").into(), String::new()));
        }
        for u in list.iter().take(SHOWN) {
            out.push(Row::Info(u.name.clone(), state(u)));
            if !u.path.is_empty() {
                let skip = u.path.chars().count().saturating_sub(70);
                let tail: String = u.path.chars().skip(skip).collect();
                out.push(Row::Info(String::new(), if skip > 0 { format!("…{tail}") } else { tail }));
            }
        }
    }
    out.extend([
        Row::Header(not_shown().into()),
        Row::Info(t!("Список ведёт сама Windows. Она сама или программа с правами администратора может обойти его", "Windows keeps this list. Windows itself, or a program with admin rights, can get around it", ja: "この一覧は Windows が記録します。Windows 自体や管理者権限のプログラムは回避できます", pt: "O Windows mantém esta lista. Ele próprio, ou um programa com direitos de administrador, pode contorná-la", zh: "此列表由 Windows 记录。Windows 自身或拥有管理员权限的程序可以绕过它", es: "Windows lleva esta lista. El propio Windows, o un programa con permisos de administrador, puede eludirla", de: "Diese Liste führt Windows. Windows selbst oder ein Programm mit Adminrechten kann sie umgehen", fr: "Windows tient cette liste. Windows lui-même, ou un programme administrateur, peut la contourner", tr: "Bu listeyi Windows tutar. Windows’un kendisi veya yönetici haklı bir program onu aşabilir", tw: "此清單由 Windows 記錄。Windows 本身或具系統管理員權限的程式可以繞過它", ko: "이 목록은 Windows가 기록합니다. Windows 자체나 관리자 권한 프로그램은 이를 우회할 수 있습니다", uk: "Список веде сама Windows. Вона сама або програма з правами адміністратора може його обійти").into(), String::new()),
        Row::Info(t!("Запись экрана и нажатий клавиш здесь не видна", "Recording of the screen or of the keys does not appear here", ja: "画面やキー入力の記録はここに表示されません", pt: "Gravação da tela ou das teclas não aparece aqui", zh: "屏幕录制和键盘记录不会显示在这里", es: "La grabación de la pantalla o de las teclas no aparece aquí", de: "Aufzeichnung von Bildschirm oder Tasten erscheint hier nicht", fr: "L’enregistrement de l’écran ou des touches n’apparaît pas ici", tr: "Ekran veya tuş kaydı burada görünmez", tw: "螢幕錄製和鍵盤記錄不會顯示在這裡", ko: "화면 녹화나 키 입력 기록은 여기에 표시되지 않습니다", uk: "Запис екрана й натискань клавіш тут не видно").into(), String::new()),
        Row::Info(t!("Надёжнее всего закрыть камеру шторкой", "A cover over the camera is the surest protection", ja: "最も確実なのはカメラを物理的に覆うことです", pt: "Uma tampa na câmera é a proteção mais segura", zh: "最可靠的方法是用盖子遮住摄像头", es: "Lo más seguro es tapar la cámara", de: "Am sichersten ist eine Abdeckung auf der Kamera", fr: "Un cache sur la caméra reste la protection la plus sûre", tr: "En güvenli koruma kamerayı kapatan bir kapaktır", tw: "最可靠的方法是用遮蓋擋住攝影機", ko: "가장 확실한 방법은 카메라 덮개입니다", uk: "Найнадійніше закрити камеру шторкою").into(), String::new()),
    ]);
    out
}
