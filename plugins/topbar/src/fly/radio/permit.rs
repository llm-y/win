//! Windows refused to switch a radio ("Let apps control device radios" is off): asked here, in place of Windows' page.
use super::*;

const RADIOS: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\radios";

/// A click on the first row gives the permission; the second one is Windows' page, for a PC where it is locked for all users.
pub(in crate::fly) unsafe fn permit_menu() {
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    let items = vec![
        MItem::head(t!("Windows не даёт приложениям управлять Wi-Fi и Bluetooth", "Windows does not let apps switch Wi-Fi and Bluetooth", ja: "Windows がアプリによる Wi-Fi と Bluetooth の切り替えを許可していません", pt: "O Windows não deixa os apps ligar Wi-Fi e Bluetooth", zh: "Windows 不允许应用切换 Wi-Fi 和蓝牙", es: "Windows no deja que las apps cambien Wi-Fi y Bluetooth", de: "Windows lässt Apps WLAN und Bluetooth nicht schalten", fr: "Windows empêche les applis de gérer Wi-Fi et Bluetooth", tr: "Windows, uygulamaların Wi-Fi ve Bluetooth'u değiştirmesine izin vermiyor", tw: "Windows 不允許應用程式切換 Wi-Fi 和藍牙", uk: "Windows не дозволяє програмам керувати Wi-Fi і Bluetooth", cs: "Windows nedovoluje aplikacím přepínat Wi-Fi a Bluetooth", ko: "Windows에서 앱의 Wi-Fi 및 Bluetooth 전환을 허용하지 않습니다")),
        MItem::new(t!("Разрешить", "Allow", ja: "許可する", pt: "Permitir", zh: "允许", es: "Permitir", de: "Erlauben", fr: "Autoriser", tr: "İzin ver", tw: "允許", uk: "Дозволити", cs: "Povolit", ko: "허용")),
        MItem::new(t!("Параметры Windows", "Windows settings", ja: "Windows の設定", pt: "Configurações do Windows", zh: "Windows 设置", es: "Configuración de Windows", de: "Windows-Einstellungen", fr: "Paramètres Windows", tr: "Windows ayarları", tw: "Windows 設定", uk: "Параметри Windows", cs: "Nastavení Windows", ko: "Windows 설정")).sep(),
    ];
    menu(if vert() { pt.y } else { pt.x }, None, items, |i| match i {
        1 if winy_common::reg::set_text(RADIOS, "Value", "Allow") => {
            crate::quick::refresh();
            toggle(Kind::Quick);
        }
        _ => open(&wide("ms-settings:privacy-radios")),
    });
}
