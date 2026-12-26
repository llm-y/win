//! The strip at the top: it is the title bar too, with the buttons of the reader at its left and Windows' three at its right.
use super::{pages::Zoom, view::{VIEW, current}};
use crate::{draw, gui::*, theme};
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::{caption::{Strip, room}, style::pal, t};

pub(super) const HEIGHT: i32 = 40;
pub(super) const OPEN: usize = 1;
pub(super) const PRINT: usize = 2;
pub(super) const BACK: usize = 3;
pub(super) const NUMBER: usize = 4;
pub(super) const NEXT: usize = 5;
pub(super) const SMALLER: usize = 6;
pub(super) const LARGER: usize = 7;
pub(super) const FIT: usize = 8;
pub(super) const FULL: usize = 9;
pub(super) const ESCAPE: usize = 10;
pub(super) const CLOSE: usize = 11;

/// (command, width, a gap before it) in logical pixels.
const PARTS: [(usize, i32, i32); 8] = [(OPEN, 36, 4), (PRINT, 36, 0), (BACK, 32, 12), (NUMBER, 84, 0), (NEXT, 32, 0), (SMALLER, 32, 12), (LARGER, 32, 52), (FIT, 36, 4)];

pub(super) fn strip(h: HWND) -> Strip {
    Strip { h, on: h, dpi: px(96), height: px(HEIGHT), smallest: (px(620), px(360)) }
}

fn places() -> Vec<(usize, RECT)> {
    let mut x = 0;
    PARTS.iter().map(|&(id, w, gap)| {
        x += gap;
        let r = RECT { left: px(x), top: px(5), right: px(x + w), bottom: px(HEIGHT - 5) };
        x += w;
        (id, r)
    }).collect()
}

/// The button at this point of the window; 0: none.
pub(super) fn hit(at: (i32, i32)) -> usize {
    places().into_iter().find(|(_, r)| draw::inside(r, at)).map_or(0, |p| p.0)
}

pub(super) fn hint(id: usize) -> &'static str {
    match id {
        OPEN => t!("Открыть (Ctrl+O)", "Open (Ctrl+O)", ja: "開く (Ctrl+O)", pt: "Abrir (Ctrl+O)", zh: "打开 (Ctrl+O)", es: "Abrir (Ctrl+O)", de: "Öffnen (Strg+O)", fr: "Ouvrir (Ctrl+O)", tr: "Aç (Ctrl+O)", tw: "開啟 (Ctrl+O)", ko: "열기 (Ctrl+O)", uk: "Відкрити (Ctrl+O)"),
        PRINT => t!("Печать (Ctrl+P)", "Print (Ctrl+P)", ja: "印刷 (Ctrl+P)", pt: "Imprimir (Ctrl+P)", zh: "打印 (Ctrl+P)", es: "Imprimir (Ctrl+P)", de: "Drucken (Strg+P)", fr: "Imprimer (Ctrl+P)", tr: "Yazdır (Ctrl+P)", tw: "列印 (Ctrl+P)", ko: "인쇄 (Ctrl+P)", uk: "Друк (Ctrl+P)"),
        BACK => t!("Предыдущая страница", "Previous page", ja: "前のページ", pt: "Página anterior", zh: "上一页", es: "Página anterior", de: "Vorherige Seite", fr: "Page précédente", tr: "Önceki sayfa", tw: "上一頁", ko: "이전 페이지", uk: "Попередня сторінка"),
        NUMBER => t!("Перейти к странице (Ctrl+G)", "Go to page (Ctrl+G)", ja: "ページへ移動 (Ctrl+G)", pt: "Ir para a página (Ctrl+G)", zh: "转到页面 (Ctrl+G)", es: "Ir a la página (Ctrl+G)", de: "Gehe zu Seite (Strg+G)", fr: "Aller à la page (Ctrl+G)", tr: "Sayfaya git (Ctrl+G)", tw: "移至頁面 (Ctrl+G)", ko: "페이지로 이동 (Ctrl+G)", uk: "Перейти до сторінки (Ctrl+G)"),
        NEXT => t!("Следующая страница", "Next page", ja: "次のページ", pt: "Próxima página", zh: "下一页", es: "Página siguiente", de: "Nächste Seite", fr: "Page suivante", tr: "Sonraki sayfa", tw: "下一頁", ko: "다음 페이지", uk: "Наступна сторінка"),
        SMALLER => t!("Мельче (Ctrl+−)", "Smaller (Ctrl+−)", ja: "縮小 (Ctrl+−)", pt: "Diminuir (Ctrl+−)", zh: "缩小 (Ctrl+−)", es: "Reducir (Ctrl+−)", de: "Kleiner (Strg+−)", fr: "Réduire (Ctrl+−)", tr: "Küçült (Ctrl+−)", tw: "縮小 (Ctrl+−)", ko: "축소 (Ctrl+−)", uk: "Менше (Ctrl+−)"),
        LARGER => t!("Крупнее (Ctrl++)", "Larger (Ctrl++)", ja: "拡大 (Ctrl++)", pt: "Aumentar (Ctrl++)", zh: "放大 (Ctrl++)", es: "Ampliar (Ctrl++)", de: "Größer (Strg++)", fr: "Agrandir (Ctrl++)", tr: "Büyüt (Ctrl++)", tw: "放大 (Ctrl++)", ko: "확대 (Ctrl++)", uk: "Більше (Ctrl++)"),
        FIT => t!("По ширине или страница целиком (Ctrl+0)", "Fit the width or the whole page (Ctrl+0)", ja: "幅に合わせる／ページ全体 (Ctrl+0)", pt: "Ajustar à largura ou página inteira (Ctrl+0)", zh: "适合宽度或整页 (Ctrl+0)", es: "Ajustar al ancho o página entera (Ctrl+0)", de: "Breite oder ganze Seite (Strg+0)", fr: "Largeur ou page entière (Ctrl+0)", tr: "Genişliğe veya sayfaya sığdır (Ctrl+0)", tw: "符合寬度或整頁 (Ctrl+0)", ko: "너비 또는 전체 페이지 맞춤 (Ctrl+0)", uk: "За шириною або ціла сторінка (Ctrl+0)"),
        _ => "",
    }
}

pub(super) fn paint(dc: HDC, h: HWND, hot: usize) {
    let p = pal();
    let (cx, _) = client(h);
    draw::fill(dc, &RECT { left: 0, top: 0, right: cx, bottom: px(HEIGHT) }, theme::strip());
    let (count, percent, zoom, name) = VIEW.with_borrow(|v| (v.sizes.len(), v.laid.percent, v.zoom, v.path.file_name().unwrap_or_default().to_string_lossy().into_owned()));
    let small = draw::Font::new(theme::ui_face(), 9, 400);
    let middle = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
    let mut end = 0;
    for (id, r) in places() {
        end = r.right;
        let ink = if id == OPEN || count > 0 { p.text } else { p.dim };
        if hot == id && (id == OPEN || count > 0) {
            draw::round(dc, &r, px(8), p.hover, None);
        }
        let sign = match id {
            OPEN => "\u{E8E5}",
            PRINT => "\u{E749}",
            BACK => "\u{E76B}",
            NEXT => "\u{E76C}",
            SMALLER => "\u{E738}",
            LARGER => "\u{E710}",
            FIT if zoom == Zoom::Width => "\u{E9A6}",
            FIT => "\u{E740}",
            _ => {
                let s = if count > 0 { format!("{} / {count}", current(h) + 1) } else { "–".into() };
                draw::text(dc, &s, r, ink, &small, middle);
                continue;
            }
        };
        draw::glyph(dc, sign, r, ink, 11);
        if id == SMALLER && count > 0 {
            draw::text(dc, &format!("{percent} %"), RECT { left: r.right, right: r.right + px(52), ..r }, p.dim, &small, middle);
        }
    }
    let title = RECT { left: end + px(16), top: 0, right: cx - room(px(96)), bottom: px(HEIGHT) };
    draw::text(dc, if name.is_empty() { "Winy PDF" } else { &name }, title, p.dim, &small, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    for b in strip(h).buttons(theme::strip(), p.text, p.dim) {
        if let Some(back) = b.back {
            draw::fill(dc, &b.place, back);
        }
        draw::glyph(dc, &b.sign.to_string(), b.place, b.ink, 8);
    }
}

#[cfg(test)]
#[test]
fn the_buttons_leave_room_for_windows_own() {
    let last = places().last().unwrap().1.right;
    assert!(last <= px(620) - room(px(96)));
    assert_eq!((hit((px(10), px(20))), hit((px(10), 0)), hit((last, px(20)))), (OPEN, 0, 0));
}
