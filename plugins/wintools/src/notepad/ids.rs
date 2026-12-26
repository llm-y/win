//! Command numbers of the menus and shortcuts. 90..=139 belong to the buttons and boxes of the window, 200.. to the tabs.
macro_rules! ids {
    ($($name:ident = $n:literal)*) => { $(pub(super) const $name: usize = $n;)* };
}

ids! {
    NEW = 1 OPEN = 2 SAVE = 3 SAVE_AS = 4 EXIT = 5 FIND = 6 NEXT = 7 ALL = 8 PRINT = 9 CLOSE = 10 UNDO = 11 REDO = 12 REPLACE = 13 FONT = 14
    ZOOM_IN = 15 ZOOM_OUT = 16 ZOOM_0 = 17 NEXT_TAB = 18 RESTORE = 19 CUT = 20 COPY = 21 PASTE = 22 PREVIEW = 23
    REOPEN = 30 RECENT = 31 SAVE_ALL = 32 RELOAD = 33 COPY_PATH = 34 SHOW_FOLDER = 35 PREV_TAB = 36
    DUPLICATE = 40 DELETE_LINE = 41 LINE_UP = 42 LINE_DOWN = 43 JOIN = 44 COMMENT = 45 BLOCK = 46 UPPER = 47 LOWER = 48 TITLE = 49 SAME = 50 COLUMN = 51
    PREV = 55 FOLDER = 56 GOTO = 57 BRACE = 58 MARK = 59 MARK_NEXT = 60 MARK_PREV = 61 MARK_CLEAR = 62
    WRAP = 65 MARKS = 66 NUMBERS = 67 GUIDES = 68 SUGGEST = 69 FOLD = 70 UNFOLD = 71 SPLIT = 72 LANGUAGE = 73 ENCODING = 74 LINE_ENDS = 75 INDENT = 76
    SORT = 77 SORT_DOWN = 78 SORT_NUMBERS = 79 REVERSE = 80 UNIQUE = 81 NO_EMPTY = 82 TRIM = 83 TO_SPACES = 84 TO_TABS = 85
    RECORD = 86 PLAY = 87 PLAY_MANY = 88 COMPARE = 89
    // 140..: picked from the small menus of the status line
    ENC_0 = 140 READ_ANSI = 146 READ_UTF8 = 147 EOL_0 = 150 TAB_0 = 160 USE_SPACES = 169 RECENT_0 = 170 LANG_0 = 400
}
