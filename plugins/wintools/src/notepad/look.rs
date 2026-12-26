//! How the text looks: font, margins and the colours of code, all from the current style and the saved settings.
use super::{lang, lang::LANGS, prefs, state::ZOOM};
use crate::{anim::mix, gui::*, sci::{msgs::*, set_lexer, with}};
use winy_common::style::{pal, rgb, style};

pub(super) const FOUND: usize = 9; // indicator: every match of the find bar
pub(super) const SAME: usize = 8; // indicator: the selected word elsewhere
pub(super) const BOOKMARK: usize = 1; // marker
const NUMBERS: usize = 0; // margins
const HISTORY: usize = 1;
const MARKS: usize = 2;
const FOLDS: usize = 3;
const LINE_NUMBER: usize = 33; // STYLE_*
const DEFAULT: usize = 32;
/// Bigger texts stay plain, or every keystroke would wait for the colours.
const MOST_COLOURED: isize = 20 << 20;
/// Beyond this lines are not wrapped (each would have to be measured) and characters not counted.
pub(super) const BIG: isize = 4 << 20;

fn prop() -> Vec<u16> {
    w("wr-lang")
}

/// The language of a box, as an index into LANGS. A window property, so that a style change finds it too.
pub(super) fn lang_of(e: HWND) -> usize {
    (unsafe { GetPropW(e, prop().as_ptr()) } as usize).min(LANGS.len() - 1)
}

pub(super) fn set_lang(e: HWND, i: usize) {
    let i = if i < LANGS.len() && crate::sci::len(e) <= MOST_COLOURED { i } else { 0 };
    unsafe { SetPropW(e, prop().as_ptr(), i as HANDLE) };
    let l = &LANGS[i];
    set_lexer(e, l.lexer);
    for (k, v) in lang::PROPS.iter().chain(l.props) {
        let (k, v) = (format!("{k}\0"), format!("{v}\0"));
        send(e, SCI_SETPROPERTY, k.as_ptr() as usize, v.as_ptr() as isize);
    }
    for (set, words) in l.words {
        with(e, SCI_SETKEYWORDS, *set, words);
    }
    apply(e);
}

/// The second view of a text: the lexer is the text's and is there already, only the look belongs to the box.
pub(super) fn adopt(e: HWND, i: usize) {
    unsafe { SetPropW(e, prop().as_ptr(), i as HANDLE) };
    apply(e);
}

/// The colour of a class of `lang/styles.rs`; None = the plain text's.
fn colour(class: char) -> Option<u32> {
    let p = pal();
    let (dark, light) = match class {
        'c' => (rgb(122, 153, 114), rgb(66, 120, 58)),
        's' => (rgb(214, 165, 128), rgb(163, 60, 20)),
        'n' => (rgb(181, 206, 168), rgb(18, 112, 84)),
        'k' | 'g' => (rgb(120, 172, 255), rgb(24, 74, 200)),
        't' => (rgb(94, 200, 180), rgb(24, 108, 126)),
        'p' => (rgb(200, 150, 224), rgb(138, 48, 158)),
        'f' => (rgb(222, 208, 154), rgb(112, 82, 18)),
        'v' => (rgb(156, 206, 242), rgb(20, 82, 142)),
        'e' | '-' => (rgb(244, 118, 118), rgb(190, 30, 30)),
        '+' => (rgb(112, 200, 122), rgb(22, 118, 44)),
        'h' | 'l' => return Some(p.accent),
        'o' => return Some(mix(p.text, p.dim, 0.5)),
        _ => return None,
    };
    Some(if style().light() { light } else { dark })
}

/// Everything a style or settings change can alter. The text and its undo steps stay as they are.
pub fn apply(e: HWND) {
    let (p, s) = (pal(), prefs::get());
    let plain = |n: usize, fore: u32, back: u32| {
        send(e, SCI_STYLESETFORE, n, fore as isize);
        send(e, SCI_STYLESETBACK, n, back as isize);
    };
    with(e, SCI_STYLESETFONT, DEFAULT, &s.face);
    send(e, SCI_STYLESETSIZEFRACTIONAL, DEFAULT, s.size as isize);
    send(e, SCI_STYLESETBOLD, DEFAULT, s.bold as isize);
    send(e, SCI_STYLESETITALIC, DEFAULT, s.italic as isize);
    plain(DEFAULT, p.text, p.bg);
    send(e, SCI_STYLECLEARALL, 0, 0);
    for (n, class) in lang::styles::parse(lang::styles::of(LANGS[lang_of(e)].lexer)) {
        if let Some(c) = colour(class) {
            send(e, SCI_STYLESETFORE, n, c as isize);
        }
        match class {
            'b' | 'h' => _ = send(e, SCI_STYLESETBOLD, n, 1),
            'i' => _ = send(e, SCI_STYLESETITALIC, n, 1),
            'l' => _ = send(e, SCI_STYLESETUNDERLINE, n, 1),
            _ => {}
        }
    }
    plain(LINE_NUMBER, mix(p.dim, p.bg, 0.3), p.bg);
    plain(34, p.accent, mix(p.bg, p.accent, 0.25)); // the two brackets that belong together
    plain(35, p.text, mix(p.bg, rgb(230, 60, 60), 0.45)); // a bracket without its other half
    plain(37, mix(p.line, p.dim, 0.3), p.bg); // indentation lines
    elements(e);
    margins(e);
    let tab = s.tab;
    send(e, SCI_SETTABWIDTH, tab, 0);
    send(e, SCI_SETINDENT, tab, 0);
    send(e, SCI_SETUSETABS, !s.spaces as usize, 0);
    send(e, SCI_SETWRAPMODE, (s.wrap && crate::sci::len(e) < BIG) as usize, 0);
    send(e, SCI_SETVIEWWS, s.marks as usize, 0);
    send(e, SCI_SETINDENTATIONGUIDES, if s.guides { 3 } else { 0 }, 0);
    send(e, SCI_SETZOOM, ZOOM.get() as usize, 0);
    super::preview::changed();
}

/// Selection, caret, word list, search marks. These colours carry their opacity in the top byte.
fn elements(e: HWND) {
    let p = pal();
    let solid = |c: u32| (c | 0xFF00_0000) as isize;
    let quiet = mix(p.bg, p.text, 0.18);
    for (element, c) in [
        (0, p.text), (1, mix(p.bg, p.text, 0.06)), (2, p.text), (3, mix(p.bg, p.accent, 0.4)),
        (11, mix(p.bg, p.accent, 0.42)), (13, mix(p.bg, p.accent, 0.32)), (15, quiet), (17, quiet), (19, quiet),
        (40, p.accent), (41, p.accent), (50, mix(p.bg, p.text, 0.045)), (60, mix(p.bg, p.dim, 0.7)), (80, p.line), (81, p.line),
    ] {
        send(e, SCI_SETELEMENTCOLOUR, element, solid(c));
    }
    send(e, SCI_SETCARETWIDTH, px(2) as usize, 0);
    for (n, c, fill) in [(SAME, p.text, 40), (FOUND, rgb(255, 176, 32), 90)] {
        send(e, SCI_INDICSETSTYLE, n, 7);
        send(e, SCI_INDICSETFORE, n, c as isize);
        send(e, SCI_INDICSETALPHA, n, fill);
        send(e, SCI_INDICSETOUTLINEALPHA, n, fill);
        send(e, SCI_INDICSETUNDER, n, 1);
    }
}

fn margins(e: HWND) {
    let p = pal();
    let folds = !LANGS[lang_of(e)].lexer.is_empty();
    // what each margin shows: (margin, kind, markers, width)
    for (m, kind, mask, width) in [(HISTORY, 0, 0x01E0_0000u32, px(3)), (MARKS, 0, 1 << BOOKMARK, px(14)), (FOLDS, 0, 0xFE00_0000, if folds { px(15) } else { 0 })] {
        send(e, SCI_SETMARGINTYPEN, m, kind);
        send(e, SCI_SETMARGINMASKN, m, mask as isize);
        send(e, SCI_SETMARGINWIDTHN, m, width as isize);
    }
    send(e, SCI_SETMARGINMASKN, 4, 0);
    send(e, SCI_SETMARGINTYPEN, NUMBERS, 1);
    send(e, SCI_SETMARGINSENSITIVEN, FOLDS, 1);
    send(e, SCI_SETMARGINLEFT, 0, px(6) as isize);
    send(e, SCI_SETFOLDMARGINCOLOUR, 1, p.bg as isize);
    send(e, SCI_SETFOLDMARGINHICOLOUR, 1, p.bg as isize);
    // folds: a small arrow at the head of a block, no lines and boxes
    let ink = mix(p.dim, p.bg, 0.2);
    for (n, shape) in [(25, 2), (26, 6), (27, 5), (28, 5), (29, 5), (30, 2), (31, 6)] {
        marker(e, n, shape, ink);
    }
    marker(e, BOOKMARK, 31, p.accent);
    for (n, c) in [(21, p.dim), (22, rgb(70, 170, 90)), (23, rgb(230, 150, 40)), (24, rgb(150, 180, 70))] {
        marker(e, n, 26, c);
    }
    number_width(e);
}

fn marker(e: HWND, n: usize, shape: isize, c: u32) {
    send(e, SCI_MARKERDEFINE, n, shape);
    send(e, SCI_MARKERSETFORE, n, c as isize);
    send(e, SCI_MARKERSETBACK, n, c as isize);
}

/// The number margin is as wide as the last line's number (three digits at least), so it seldom moves.
pub(super) fn number_width(e: HWND) {
    let lines = send(e, SCI_GETLINECOUNT, 0, 0);
    let width = if prefs::get().numbers { with(e, SCI_TEXTWIDTH, LINE_NUMBER, &"9".repeat(lines.to_string().len().max(3) + 1)) as i32 + px(6) } else { 0 };
    send(e, SCI_SETMARGINWIDTHN, NUMBERS, width as isize);
}

/// What is set once for a new box.
pub(super) fn prepare(e: HWND) {
    send(e, SCI_SETMARGINS, 5, 0);
    send(e, SCI_USEPOPUP, 0, 0); // the menu of the right button is ours
    send(e, SCI_SETMODEVENTMASK, 3, 0); // text put in or taken out; nothing else is worth a message
    send(e, SCI_SETMULTIPLESELECTION, 1, 0);
    send(e, SCI_SETADDITIONALSELECTIONTYPING, 1, 0);
    send(e, SCI_SETMULTIPASTE, 1, 0);
    send(e, SCI_SETVIRTUALSPACEOPTIONS, 1, 0); // a column selection may run past the line's end
    send(e, SCI_SETAUTOMATICFOLD, 7, 0);
    send(e, SCI_SETTABINDENTS, 1, 0);
    send(e, SCI_SETBACKSPACEUNINDENTS, 1, 0);
    send(e, SCI_SETWRAPINDENTMODE, 1, 0);
    send(e, SCI_SETSCROLLWIDTH, 1, 0);
    send(e, SCI_SETSCROLLWIDTHTRACKING, 1, 0);
    send(e, SCI_AUTOCSETIGNORECASE, 1, 0);
    send(e, SCI_AUTOCSETORDER, 1, 0);
    send(e, SCI_AUTOCSETMAXHEIGHT, 8, 0);
    send(e, SCI_SETEXTRADESCENT, px(2) as usize, 0);
}
