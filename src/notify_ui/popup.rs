use super::card::{Card, Icon, Part, W};
use super::toast::{label_not_now, label_update_now, launch_update, notify_body, notify_title};
use crate::*;

const TIMER_DISMISS: usize = 1;
const STAY: u32 = 20_000;

struct NotifyData {
    version: String,
    scale: f32,
    hover: Option<Part>,
}

thread_local! {
    static ND: std::cell::RefCell<Option<NotifyData>> = const { std::cell::RefCell::new(None) };
}


// ---------- custom popup fallback (used when `topbar` is installed) ----------

pub(super) fn spx(s: f32, v: f32) -> i32 {
    (v * s).round() as i32
}

fn card(version: &str) -> Card {
    Card { icon: Icon::New, title: notify_title(version), body: notify_body().to_string(), link: false, left: label_not_now(), right: label_update_now() }
}

fn hit(lp: LPARAM) -> Option<Part> {
    ND.with_borrow(|d| {
        let n = d.as_ref()?;
        let c = card(&n.version);
        c.hit(lp, n.scale, unsafe { c.height(n.scale) })
    })
}

pub(super) unsafe fn n_round_fill(g: *mut GpGraphics, b: Box4, rad: f32, s: f32, color: u32) {
    let (x, y, w, h) = (b[0] * s, b[1] * s, (b[2] - b[0]) * s, (b[3] - b[1]) * s);
    let d = (rad * 2.0 * s).min(h).min(w).max(0.01);
    let mut path = null_mut::<GpPath>();
    GdipCreatePath(FillModeAlternate, &mut path);
    GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(path);
    let mut br = null_mut::<GpSolidFill>();
    GdipCreateSolidFill(argb(color, 255), &mut br);
    GdipFillPath(g, br as *mut GpBrush, path);
    GdipDeleteBrush(br as *mut GpBrush);
    GdipDeletePath(path);
}

pub(super) unsafe fn n_round_box(g: *mut GpGraphics, b: Box4, rad: f32, s: f32, fill: u32, line: u32) {
    if line != fill {
        n_round_fill(g, b, rad, s, line);
        let i = 1.0 / s;
        n_round_fill(g, [b[0] + i, b[1] + i, b[2] - i, b[3] - i], rad - i, s, fill);
    } else {
        n_round_fill(g, b, rad, s, fill);
    }
}

pub(super) unsafe fn n_text(dc: HDC, text: &str, b: Box4, s: f32, size: f32, wt: i32, color: u32, flags: u32) {
    let f = CreateFontW(-spx(s, size), 0, 0, 0, wt, 0, 0, 0, 1, 0, 0, 5, 0, wide(winy_common::style::sans_face()).as_ptr());
    let of = SelectObject(dc, f);
    SetTextColor(dc, color);
    SetBkMode(dc, TRANSPARENT as i32);
    let mut r = RECT { left: spx(s, b[0]), top: spx(s, b[1]), right: spx(s, b[2]), bottom: spx(s, b[3]) };
    DrawTextW(dc, wide(text).as_ptr(), -1, &mut r, flags | DT_NOPREFIX);
    SelectObject(dc, of);
    DeleteObject(f);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let Some((c, s, hover)) = ND.with_borrow(|d| d.as_ref().map(|n| (card(&n.version), n.scale, n.hover))) else { return DefWindowProcW(hwnd, msg, wp, lp) };
            c.paint(hwnd, s, hover);
        }
        WM_ERASEBKGND => return 1,
        WM_TIMER if wp == TIMER_DISMISS => {
            DestroyWindow(hwnd);
        }
        WM_MOUSEMOVE => {
            SetTimer(hwnd, TIMER_DISMISS, STAY, None); // being read: the time starts again
            let h = hit(lp);
            if ND.with_borrow_mut(|d| d.as_mut().is_some_and(|n| std::mem::replace(&mut n.hover, h) != h)) {
                InvalidateRect(hwnd, null(), 0);
            }
        }
        WM_LBUTTONUP => {
            let Some(part) = hit(lp) else { return 0 };
            if part == Part::Right {
                launch_update(&ND.with_borrow(|d| d.as_ref().map(|n| n.version.clone()).unwrap_or_default()));
            }
            DestroyWindow(hwnd);
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

pub(super) fn show_custom_popup(version: &str) {
    let s = ui::scale();
    ND.set(Some(NotifyData { version: version.to_string(), scale: s, hover: None }));
    unsafe {
        let h = card(version).height(s);
        popup_window("WinyUpdateNotify", wndproc, s, W, h, |hwnd| {
            SetTimer(hwnd, TIMER_DISMISS, STAY, None);
        });
    }
}

/// The lower right corner, above the bar: x, y, width, height in px.
pub(super) unsafe fn place(s: f32, w: f32, h: f32) -> (i32, i32, i32, i32) {
    let (w, h) = (spx(s, w), spx(s, h));
    let mut wa = RECT::default();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut wa as *mut RECT).cast(), 0);
    let x = wa.right - w - spx(s, 14.0);
    let mut y = wa.bottom - h - spx(s, 14.0);
    // Keep the popup clear of a bottom-docked bar/taskbar (e.g. floating topbar) if it sits inside the work area.
    let tray = FindWindowW(wide("Shell_TrayWnd").as_ptr(), null());
    if !tray.is_null() && IsWindowVisible(tray) != 0 {
        let mut tr = RECT::default();
        if GetWindowRect(tray, &mut tr) != 0 && tr.top > wa.top + h && tr.top < y + h {
            y = tr.top - h - spx(s, 12.0);
        }
    }
    (x, y, w, h)
}

type WndProc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

/// Shows a `w` x `h` popup at the lower right, above the bar, and runs it until it is closed.
pub(super) unsafe fn popup_window(class: &str, wndproc: WndProc, s: f32, w: f32, h: f32, ready: impl FnOnce(HWND)) {
    let (mut token, mut input): (usize, GdiplusStartupInput) = (0, zeroed());
    input.GdiplusVersion = 1;
    GdiplusStartup(&mut token, &input, null_mut());
    let hi = GetModuleHandleW(null());
    let cls = wide(class);
    RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: cls.as_ptr(), ..zeroed() });

    let (x, y, w, h) = place(s, w, h);
    let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    let hwnd = CreateWindowExW(ex, cls.as_ptr(), wide("Winy Update").as_ptr(), WS_POPUP | WS_VISIBLE, x, y, w, h, null_mut(), null_mut(), hi, null());
    let corner: i32 = 2; // DWMWCP_ROUND on Win11 (harmlessly ignored on Win10)
    DwmSetWindowAttribute(hwnd, 33, (&corner as *const i32).cast(), 4);
    ready(hwnd);
    let mut m: MSG = zeroed();
    while winy_common::msg::next(&mut m) {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
}
