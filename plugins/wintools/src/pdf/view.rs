//! The open document and what of it is shown.
use super::{bar, engine::{Drawn, Engine, Failure, Opened}, pages::*, paper, picture::Picture};
use crate::gui::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::{t, tf};

pub(super) struct View {
    pub(super) path: PathBuf,
    password: Option<String>,
    engine: Option<Engine>,
    id: u32,
    pub(super) sizes: Vec<(f32, f32)>,
    pub(super) zoom: Zoom,
    pub(super) laid: Laid,
    pub(super) at: (i32, i32),
    /// Drawn pages with the width they were asked for; those near the window only.
    pub(super) pictures: HashMap<usize, (i32, Option<Picture>)>,
    /// What stands in the middle while there is no page.
    pub(super) note: String,
    pub(super) full: Option<WINDOWPLACEMENT>,
}

thread_local! {
    pub(super) static VIEW: RefCell<View> = RefCell::new(View {
        path: PathBuf::new(), password: None, engine: None, id: 0, sizes: vec![], zoom: Zoom::Width, laid: Laid::default(), at: (0, 0),
        pictures: HashMap::new(), note: String::new(), full: None,
    });
}

impl View {
    pub(super) fn close(&mut self) {
        (self.engine, self.id) = (None, self.id + 1);
        self.pictures.clear();
    }
}

/// The part of the window below the strip.
pub(super) fn area(h: HWND) -> RECT {
    let (cx, cy) = client(h);
    let full = VIEW.with_borrow(|v| v.full.is_some());
    RECT { left: 0, top: if full { 0 } else { px(bar::HEIGHT) }, right: cx, bottom: cy }
}

fn room(h: HWND) -> (i32, i32) {
    let r = area(h);
    (r.right - r.left, (r.bottom - r.top).max(0))
}

pub(super) fn redraw(h: HWND) {
    unsafe { InvalidateRect(h, std::ptr::null(), 0) };
}

pub(super) fn open(h: HWND, path: PathBuf, password: Option<String>) {
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    VIEW.with_borrow_mut(|v| {
        v.id += 1;
        v.engine = Some(Engine::open(h, v.id, path.clone(), password.clone()));
        (v.path, v.password, v.at) = (path, password, (0, 0));
        (v.sizes, v.pictures, v.laid) = (vec![], HashMap::new(), Laid::default());
        v.note = t!("Открывается…", "Opening…", ja: "開いています…", pt: "Abrindo…", zh: "正在打开…", es: "Abriendo…", de: "Wird geöffnet …", fr: "Ouverture…", tr: "Açılıyor…", tw: "正在開啟…", ko: "여는 중…", uk: "Відкривається…").into();
    });
    set_text(h, &format!("{name} - Winy PDF"));
    redraw(h);
}

pub(super) fn opened(h: HWND, o: Opened) {
    if VIEW.with_borrow(|v| v.id != o.id) {
        return; // another file was opened meanwhile
    }
    match o.sizes {
        Ok(sizes) => {
            VIEW.with_borrow_mut(|v| {
                v.note = if sizes.is_empty() { t!("В документе нет страниц", "This document has no pages", ja: "このドキュメントにはページがありません", pt: "Este documento não tem páginas", zh: "此文档没有页面", es: "Este documento no tiene páginas", de: "Dieses Dokument hat keine Seiten", fr: "Ce document n’a aucune page", tr: "Bu belgede sayfa yok", tw: "此文件沒有頁面", ko: "이 문서에는 페이지가 없습니다", uk: "У документі немає сторінок").into() } else { String::new() };
                v.sizes = sizes;
            });
            relay(h, None);
        }
        Err(Failure::Password) => {
            let (path, again) = VIEW.with_borrow(|v| (v.path.clone(), v.password.is_some()));
            let title = if again { t!("Неверный пароль. Попробуйте ещё раз", "Wrong password. Try again", ja: "パスワードが違います。もう一度入力してください", pt: "Senha incorreta. Tente de novo", zh: "密码错误，请重试", es: "Contraseña incorrecta. Inténtalo de nuevo", de: "Falsches Kennwort. Erneut versuchen", fr: "Mot de passe incorrect. Réessayez", tr: "Yanlış parola. Yeniden deneyin", tw: "密碼錯誤，請再試一次", ko: "암호가 틀렸습니다. 다시 시도하세요", uk: "Неправильний пароль. Спробуйте ще раз") } else { t!("Пароль документа", "The document's password", ja: "ドキュメントのパスワード", pt: "Senha do documento", zh: "文档密码", es: "Contraseña del documento", de: "Kennwort des Dokuments", fr: "Mot de passe du document", tr: "Belgenin parolası", tw: "文件密碼", ko: "문서 암호", uk: "Пароль документа") };
            match prompt_secret(h, title) {
                Some(p) => open(h, path, Some(p)),
                None => say(h, t!("Документ защищён паролем", "This document has a password", ja: "このドキュメントはパスワードで保護されています", pt: "Este documento tem senha", zh: "此文档受密码保护", es: "Este documento tiene contraseña", de: "Dieses Dokument ist mit einem Kennwort geschützt", fr: "Ce document est protégé par un mot de passe", tr: "Bu belge parola korumalı", tw: "此文件受密碼保護", ko: "이 문서는 암호로 보호되어 있습니다", uk: "Документ захищено паролем").into()),
            }
        }
        Err(Failure::Other(e)) => say(h, tf!("Не удалось открыть: {}", "Could not open it: {}", ja: "開けませんでした: {}", pt: "Não foi possível abrir: {}", zh: "无法打开：{}", es: "No se pudo abrir: {}", de: "Öffnen nicht möglich: {}", fr: "Ouverture impossible : {}", tr: "Açılamadı: {}", tw: "無法開啟：{}", ko: "열 수 없습니다: {}", uk: "Не вдалося відкрити: {}", e)),
    }
}

fn say(h: HWND, s: String) {
    VIEW.with_borrow_mut(|v| v.note = s);
    redraw(h);
}

pub(super) fn drawn(h: HWND, d: Drawn) {
    let ours = VIEW.with_borrow_mut(|v| {
        let ours = v.id == d.id && v.laid.sheets.get(d.page).is_some_and(|s| s.w == d.wide);
        if ours {
            v.pictures.insert(d.page, (d.wide, d.picture));
        }
        ours
    });
    if ours {
        redraw(h);
    }
}

/// Lays the pages out for the window as it is now. `around`: this point of the window stays over the same words.
pub(super) fn relay(h: HWND, around: Option<(i32, i32)>) {
    let room = room(h);
    VIEW.with_borrow_mut(|v| {
        let new = lay(&v.sizes, room, v.zoom, px(96));
        // when only the window changes, the top edge stays
        let hold = around.unwrap_or((room.0 / 2, 0));
        let p = new.follow(&v.laid, (v.at.0 + hold.0, v.at.1 + hold.1));
        v.at = if v.laid.sheets.is_empty() { (((new.width - room.0) / 2).max(0), 0) } else { (p.0 - hold.0, p.1 - hold.1) };
        v.at = new.clamp(v.at, room);
        v.laid = new;
    });
    fetch(h);
}

/// Asks for the pages in view that have no picture of this size yet, then their neighbours; pictures further away go.
fn fetch(h: HWND) {
    let room = room(h);
    VIEW.with_borrow_mut(|v| {
        let seen = v.laid.seen(v.at.1, v.at.1 + room.1);
        let near = seen.start.saturating_sub(1)..(seen.end + 1).min(v.laid.sheets.len());
        v.pictures.retain(|p, _| near.contains(p));
        let list = seen.clone().chain([seen.end, seen.start.wrapping_sub(1)]).filter(|p| near.contains(p));
        let list = list.filter(|p| v.pictures.get(p).is_none_or(|x| x.0 != v.laid.sheets[*p].w)).map(|p| (p, v.laid.sheets[p].w, v.laid.sheets[p].h)).collect();
        if let Some(e) = &v.engine {
            e.want(list);
        }
    });
    redraw(h);
}

pub(super) fn scroll_to(h: HWND, at: (i32, i32)) {
    let room = room(h);
    let moved = VIEW.with_borrow_mut(|v| {
        let at = v.laid.clamp(at, room);
        std::mem::replace(&mut v.at, at) != at
    });
    if moved {
        fetch(h);
    }
}

pub(super) fn scroll_by(h: HWND, dx: i32, dy: i32) {
    let at = VIEW.with_borrow(|v| v.at);
    scroll_to(h, (at.0 + dx, at.1 + dy));
}

/// Most of a window's height: a little of what was read stays in view.
pub(super) fn leaf(h: HWND, down: bool) {
    let by = (room(h).1 - px(48)).max(px(48));
    scroll_by(h, 0, if down { by } else { -by });
}

pub(super) fn current(h: HWND) -> usize {
    let room = room(h);
    VIEW.with_borrow(|v| v.laid.current(v.at.1, room.1))
}

pub(super) fn go_to(h: HWND, page: usize) {
    let to = VIEW.with_borrow(|v| v.laid.sheets.get(page).map(|s| (v.at.0, s.y - px(GAP))));
    if let Some(to) = to {
        scroll_to(h, to);
    }
}

pub(super) fn zoom(h: HWND, to: Zoom, around: Option<(i32, i32)>) {
    let r = room(h);
    VIEW.with_borrow_mut(|v| v.zoom = to);
    relay(h, around.or(Some((r.0 / 2, r.1 / 2))));
}

pub(super) fn zoom_step(h: HWND, larger: bool, around: Option<(i32, i32)>) {
    let now = VIEW.with_borrow(|v| v.laid.percent);
    zoom(h, Zoom::Percent(step(now, larger)), around);
}

pub(super) fn full_screen(h: HWND, on: bool) {
    if on == VIEW.with_borrow(|v| v.full.is_some()) {
        return;
    }
    unsafe {
        let style = GetWindowLongPtrW(h, GWL_STYLE);
        if on {
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            GetWindowPlacement(h, &mut p);
            GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m);
            VIEW.with_borrow_mut(|v| v.full = Some(p));
            SetWindowLongPtrW(h, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW as isize));
            let s = m.rcMonitor;
            SetWindowPos(h, HWND_TOP, s.left, s.top, s.right - s.left, s.bottom - s.top, SWP_FRAMECHANGED);
        } else if let Some(p) = VIEW.with_borrow_mut(|v| v.full.take()) {
            SetWindowLongPtrW(h, GWL_STYLE, style | WS_OVERLAPPEDWINDOW as isize);
            SetWindowPlacement(h, &p);
            SetWindowPos(h, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
        }
    }
    relay(h, None);
}

pub(super) fn command(h: HWND, id: usize) {
    let count = VIEW.with_borrow(|v| v.sizes.len());
    match id {
        bar::OPEN => {
            if let Some(p) = open_file(h, "PDF|*.pdf|") {
                open(h, p, None);
            }
        }
        bar::FULL => full_screen(h, VIEW.with_borrow(|v| v.full.is_none())),
        bar::ESCAPE => full_screen(h, false),
        bar::CLOSE => unsafe {
            PostMessageW(h, WM_CLOSE, 0, 0);
        },
        _ if count == 0 => {}
        bar::PRINT => {
            let (path, password) = VIEW.with_borrow(|v| (v.path.clone(), v.password.clone()));
            paper::print(h, path, password, count);
        }
        bar::BACK => go_to(h, current(h).saturating_sub(1)),
        bar::NEXT => go_to(h, current(h) + 1),
        bar::NUMBER => {
            let title = tf!("Страница (1–{})", "Page (1–{})", ja: "ページ (1～{})", pt: "Página (1–{})", zh: "页码 (1–{})", es: "Página (1–{})", de: "Seite (1–{})", fr: "Page (1–{})", tr: "Sayfa (1–{})", tw: "頁碼 (1–{})", ko: "페이지 (1–{})", uk: "Сторінка (1–{})", count);
            if let Some(n) = prompt(h, &title, &(current(h) + 1).to_string()).and_then(|s| page_number(&s, count)) {
                go_to(h, n);
            }
        }
        bar::LARGER => zoom_step(h, true, None),
        bar::SMALLER => zoom_step(h, false, None),
        bar::FIT => zoom(h, if VIEW.with_borrow(|v| v.zoom) == Zoom::Width { Zoom::Page } else { Zoom::Width }, None),
        _ => {}
    }
}
