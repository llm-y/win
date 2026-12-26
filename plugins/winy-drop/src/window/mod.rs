//! The window. One runs at a time: a second start hands its files to it.
mod files;
mod paint;
mod state;
mod texts;

use crate::layout::Hit;
use state::{App, Mode};
use std::{cell::RefCell, mem::zeroed, path::PathBuf, ptr::{null, null_mut}, sync::Mutex, time::Duration};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Gdi::InvalidateRect, GdiPlus::{GdiplusStartup, GdiplusStartupInput}},
    System::{DataExchange::COPYDATASTRUCT, LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::{
        HiDpi::*,
        Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_ESCAPE},
        Shell::{DragAcceptFiles, HDROP},
        WindowsAndMessaging::*,
    },
};
use winy_drop_net::{Config, Event, Node, proto::PORT};

const CLASS: &str = "WinyDrop";
const WM_NET: u32 = WM_APP + 1;
const WM_MOUSELEAVE: u32 = 0x02A3;
const SIZE: (i32, i32) = (420, 560);

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }
static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Gives the files to the window that is open already.
unsafe fn hand_over(paths: &str) {
    for _ in 0..30 {
        let h = FindWindowW(wide(CLASS).as_ptr(), null());
        if !h.is_null() {
            let c = COPYDATASTRUCT { dwData: 1, cbData: paths.len() as u32, lpData: paths.as_ptr() as *mut _ };
            SendMessageW(h, WM_COPYDATA, 0, &c as *const _ as isize);
            if IsIconic(h) != 0 {
                ShowWindow(h, SW_RESTORE);
            }
            SetForegroundWindow(h);
            return;
        }
        std::thread::sleep(Duration::from_millis(100)); // it is just starting
    }
}

pub(crate) fn run() {
    winy_common::crash::log_panics("winy-drop");
    let paths: Vec<String> = winy_common::launch::args().skip(1).collect();
    unsafe {
        CreateMutexW(null(), 0, wide("Local\\WinyDrop").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return hand_over(&paths.join("\n"));
        }
        let (mut token, mut input): (usize, GdiplusStartupInput) = (0, zeroed());
        input.GdiplusVersion = 1;
        GdiplusStartup(&mut token, &input, null_mut());
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let (inst, class) = (GetModuleHandleW(null()), wide(CLASS));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, hIcon: LoadIconW(inst, 1 as _), hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: class.as_ptr(), ..zeroed() });
        let dpi = GetDpiForSystem() as i32;
        let hwnd = CreateWindowExW(0, class.as_ptr(), wide("Winy Drop").as_ptr(), WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, SIZE.0 * dpi / 96, SIZE.1 * dpi / 96, null_mut(), null_mut(), inst, null());
        if hwnd.is_null() {
            return;
        }
        let real = GetDpiForWindow(hwnd) as i32;
        if real != dpi {
            SetWindowPos(hwnd, null_mut(), 0, 0, SIZE.0 * real / 96, SIZE.1 * real / 96, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        let (dir, name) = (files::downloads(), std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows".into()));
        let to = hwnd as isize;
        let node = Node::start(Config { alias: name.clone(), dir: dir.clone(), port: PORT, discover: true }, move |e| {
            EVENTS.lock().unwrap_or_else(|e| e.into_inner()).push(e);
            PostMessageW(to as HWND, WM_NET, 0, 0);
        }).ok();
        let mut app = App { node, alias: name, dir, files: Vec::new(), devices: Vec::new(), mode: Mode::Idle, hover: None, first: 0, dpi: real, fonts: paint::fonts(real, [0; 4]) };
        app.add(paths.into_iter().map(PathBuf::from));
        APP.set(Some(app));
        DragAcceptFiles(hwnd, 1);
        ChangeWindowMessageFilterEx(hwnd, winy_common::style::msg(), MSGFLT_ALLOW, null_mut());
        paint::frame(hwnd);
        ShowWindow(hwnd, SW_SHOWNORMAL);
        let mut m: MSG = zeroed();
        while winy_common::msg::next(&mut m) {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        APP.set(None); // tells the other side when something was still under way
    }
}

/// Runs `f` on the state and draws anew. No window call may run inside: it could come back here.
unsafe fn with<R: Default>(hwnd: HWND, f: impl FnOnce(&mut App) -> R) -> R {
    let r = APP.with_borrow_mut(|a| a.as_mut().map(f));
    InvalidateRect(hwnd, null(), 0);
    r.unwrap_or_default()
}

unsafe fn hit(hwnd: HWND, lp: LPARAM) -> Option<Hit> {
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    let (x, y) = ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32);
    APP.with_borrow(|a| a.as_ref().and_then(|a| a.view(rc.right * 96 / a.dpi, rc.bottom * 96 / a.dpi).hit(x * 96 / a.dpi, y * 96 / a.dpi)))
}

unsafe fn click(hwnd: HWND, what: Hit) {
    match what {
        Hit::Choose => {
            let new = files::choose(hwnd);
            with(hwnd, |a| a.add(new));
        }
        Hit::Clear => with(hwnd, |a| a.files.clear()),
        Hit::Search => with(hwnd, |a| if let Some(n) = &a.node { n.search() }),
        Hit::Device(i) => {
            // the list may change while the dialog is open: keep to the device that was clicked
            let to = with(hwnd, |a| a.files.is_empty().then(|| a.devices.get(i).map(|d| d.fingerprint.clone())).flatten());
            if to.is_some() {
                let new = files::choose(hwnd);
                with(hwnd, |a| a.add(new));
            }
            with(hwnd, |a| if let Some(i) = to.map_or(Some(i), |to| a.devices.iter().position(|d| d.fingerprint == to)) { a.send(i) });
        }
        Hit::Yes | Hit::No => {
            with(hwnd, |a| a.answer(what == Hit::Yes));
            on_top(hwnd, false);
        }
        Hit::Stop => with(hwnd, App::stop),
        Hit::Close => with(hwnd, |a| a.mode = Mode::Idle),
        Hit::Open => {
            if let Some(dir) = with(hwnd, |a| match &a.mode { Mode::Note { open, .. } => open.clone(), _ => None }) {
                winy_common::launch::program(&dir.to_string_lossy());
            }
            with(hwnd, |a| a.mode = Mode::Idle);
        }
    }
}

/// Above the other windows while somebody waits for an answer, without taking the keyboard away from what is being typed.
unsafe fn on_top(hwnd: HWND, on: bool) {
    if on && IsIconic(hwnd) != 0 {
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    SetWindowPos(hwnd, if on { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    if on {
        FlashWindowEx(&FLASHWINFO { cbSize: size_of::<FLASHWINFO>() as u32, hwnd, dwFlags: FLASHW_TRAY | FLASHW_TIMERNOFG, uCount: 0, dwTimeout: 0 });
    }
}

unsafe fn network(hwnd: HWND) {
    let new = std::mem::take(&mut *EVENTS.lock().unwrap_or_else(|e| e.into_inner()));
    for e in new {
        let gone = matches!(e, Event::OfferGone);
        if with(hwnd, |a| a.event(e)) {
            on_top(hwnd, true);
        } else if gone {
            on_top(hwnd, false);
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == winy_common::style::msg() {
        winy_common::style::reload();
        paint::frame(hwnd);
        with(hwnd, |a| a.fonts = paint::fonts(a.dpi, a.fonts));
        return 0;
    }
    match msg {
        WM_PAINT => paint::paint(hwnd),
        WM_ERASEBKGND => return 1,
        WM_NET => network(hwnd),
        WM_SIZE => with(hwnd, |_| ()),
        WM_GETMINMAXINFO if lp != 0 => {
            let dpi = GetDpiForWindow(hwnd).max(96) as i32;
            (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: 416 * dpi / 96, y: 500 * dpi / 96 };
        }
        WM_DPICHANGED if lp != 0 => {
            let (dpi, r) = ((wp & 0xFFFF) as i32, *(lp as *const RECT));
            with(hwnd, |a| (a.dpi, a.fonts) = (dpi, paint::fonts(dpi, a.fonts)));
            SetWindowPos(hwnd, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
        }
        WM_MOUSEMOVE => {
            let h = hit(hwnd, lp);
            if APP.with_borrow(|a| a.as_ref().is_some_and(|a| a.hover != h)) {
                with(hwnd, |a| a.hover = h);
            }
            TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 });
        }
        WM_MOUSELEAVE => with(hwnd, |a| a.hover = None),
        WM_SETCURSOR if (lp & 0xFFFF) as u32 == HTCLIENT && APP.with_borrow(|a| a.as_ref().is_some_and(|a| a.hover.is_some())) => {
            SetCursor(LoadCursorW(null_mut(), IDC_HAND));
            return 1;
        }
        WM_LBUTTONUP => {
            if let Some(h) = hit(hwnd, lp) {
                click(hwnd, h);
            }
        }
        WM_MOUSEWHEEL => {
            let up = ((wp >> 16) as i16) > 0;
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            with(hwnd, |a| {
                let v = a.view(rc.right * 96 / a.dpi, rc.bottom * 96 / a.dpi);
                a.first = if up { v.first.saturating_sub(1) } else { (v.first + 1).min(v.last_first()) };
            });
        }
        WM_KEYDOWN if wp == usize::from(VK_ESCAPE) => {
            let what = APP.with_borrow(|a| a.as_ref().and_then(|a| match a.mode { Mode::Asked(..) => Some(Hit::No), Mode::Note { .. } => Some(Hit::Close), _ => None }));
            if let Some(h) = what {
                click(hwnd, h);
            }
        }
        WM_DROPFILES => {
            let new = files::dropped(wp as HDROP);
            with(hwnd, |a| a.add(new));
        }
        WM_COPYDATA if lp != 0 => {
            let c = &*(lp as *const COPYDATASTRUCT);
            if c.dwData == 1 && !c.lpData.is_null() {
                let text = String::from_utf8_lossy(std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize));
                with(hwnd, |a| a.add(text.lines().map(PathBuf::from)));
            }
            return 1;
        }
        WM_CLOSE => {
            let busy = APP.with_borrow(|a| a.as_ref().is_some_and(App::busy));
            if !busy || MessageBoxW(hwnd, wide(texts::ask_close()).as_ptr(), wide("Winy Drop").as_ptr(), MB_YESNO | MB_ICONQUESTION) == IDYES {
                DestroyWindow(hwnd);
            }
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
