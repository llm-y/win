//! What the style numbers of each lexer mean (`SCE_*` in `vendor/scintilla/include/SciLexer.h`).
//! c comment, s string, n number, k keyword, t type or second keywords, o operator, p preprocessor, f function name,
//! v variable or attribute, g tag, e error, h heading, l link, + added, - removed, b bold, i italic.

pub fn of(lexer: &str) -> &'static str {
    match lexer {
        "cpp" => "c=1,2,3,15,23,24 s=6,7,12,13,14,20,21,22,25 n=4 k=5 t=16,19 p=9 o=10 e=18 v=17,27 h=26",
        "rust" => "c=1,2,3,4 n=5 k=6 t=7,8,9 s=13,14,15,21,22,23,24,25 o=16 v=18 p=19 e=20",
        "python" => "c=1,12 n=2 s=3,4,6,7,13,16,17,18,19 k=5 t=14 f=8,9 o=10 p=15 v=20",
        "hypertext" | "xml" => "g=1,2,11 v=3,4 n=5,45,122 s=6,7,19,24,25,48,49,52,53,119,120 c=9,20,29,42,43,44,124,125 p=10,12,13,17,18,21,22,23,27,28 e=26,51 k=46,47,121 v=104,123,126 o=50,127",
        "css" => "g=1 f=2,10 t=3,4,18,20,21 o=5 v=6,7,15,17,19,23 s=8,13,14 c=9 k=11 p=12,16,22",
        "json" => "n=1 s=2 e=3,13 v=4,12 p=5 c=6,7 o=8 l=9,10 k=11",
        "yaml" => "c=1 v=2 k=3 n=4 p=5,6 s=7 e=8 o=9",
        "toml" => "c=1 k=3 n=4,14 h=5 v=6 e=7,15 o=8 s=9,10,11,12 p=13",
        "props" => "c=1 h=2 o=3 p=4 v=5",
        "bash" => "e=1 c=2 n=3 k=4 s=5,6,12,13 o=7 v=9,10 p=11",
        "powershell" => "c=1,13,16 s=2,3,14,15 n=4 v=5 o=6 k=8 f=9,10,11 t=12",
        "batch" => "c=1,8 k=2 h=3 p=4 f=5 v=6 o=7",
        "sql" => "c=1,2,3,13,15 n=4 k=5 s=6,7,23 p=8,9 o=10,24 t=16,19,20,21,22 e=18",
        "mssql" => "c=1,2 n=3 s=4,8,16 o=5 v=7,12 k=9 t=10,15 f=11,13,14",
        "markdown" => "b=2,3 i=4,5 h=6,7,8,9,10,11 k=13,14 c=15,16 p=17,22,23 l=18 s=19,20,21 v=24",
        "lua" => "c=1,2,3 n=4 k=5 s=6,7,8 p=9 o=10 e=12 t=13,14,15 h=20",
        "ruby" => "e=1 c=2,3,19 n=4 k=5,29 s=6,7,12,18,20,21,22,23,24,25,26,27,28,41,42,43,44 f=8,9,15 o=10 v=13,16,17 p=14",
        "perl" => "e=1 c=2,3,21,31 n=4 k=5 s=6,7,17,18,19,20,22,23,24,25,26,27,28,29,30,42,44 o=8,10 p=9,40,41 v=12,13,14,15,16,43,54,55,57,61,62,64,65,66",
        "pascal" => "c=2,3,4 p=5,6,14 n=7,8 k=9 s=10,12,15 e=11 o=13",
        "vb" => "c=1,19,20,21 n=2,8,17,18 k=3 s=4 p=5 o=6 e=9,16 t=10,11,12 v=13 h=15",
        "makefile" => "c=1 p=2 v=3 o=4 f=5 e=9",
        "cmake" => "c=1 s=2,3,4 f=5 v=6,7 k=9,10,11,12 p=13 n=14 h=8",
        "diff" => "c=1 p=2 h=3 k=4 -=5,9,11 +=6,8,10 v=7",
        "latex" => "k=1,9 g=2,5 n=3,6 c=4,7 s=8 o=10 v=11 e=12",
        "r" => "c=1 k=2 f=3,4 n=5 s=6,7,12,13,14 o=8,10 e=11 p=15",
        "asm" => "c=1,11,15 n=2 s=3,12,16 o=4 k=6,7,14 v=8 p=9,10 e=13",
        "dart" => "c=1,2,3,4 s=5,6,7,8,9,10,11,12 p=13,22 v=15,18,21 o=16,17,19 n=20 k=23,24,25 t=26 e=27",
        "registry" => "c=1 v=2 s=3,10 n=4 t=5 h=6 -=7 p=8,9,11 o=12",
        "inno" => "c=1,7 k=2,8,9 v=3 h=4 p=5,6 s=10,11",
        "nsis" => "c=1,18 s=2,3,4,13 k=5 v=6 h=7 t=8 p=9,10,11,12,15,16,17 n=14",
        "au3" => "c=1,2 n=3 f=4,14,15 k=5 p=6,11,12 s=7,10,13 o=8 v=9",
        "matlab" => "c=1 p=2 n=3 k=4 s=5,8 o=6",
        "fortran" => "c=1 n=2 s=3,4 e=5 o=6,12 k=8 f=9,10 p=11,14 h=13",
        "haskell" => "k=2,10 n=3 s=4,5 t=6,7,8,9,12 o=11,20 c=13,14,15,16,21 p=17,18,22 e=19",
        "julia" => "c=1,14 n=2 k=3,5 t=4,18 f=20 s=6,10,15,16,17 o=7,8,21 v=11,13 p=12 e=19",
        "zig" => "c=1,2,3 n=4 o=5 s=6,7,8 p=9 f=11,12 k=13,14,15 t=16 v=17 e=18",
        "tcl" => "c=1,2,20,21 n=3 s=4,5 o=6 v=8,9 p=10,11 k=12 t=13,14,15,16,17,18,19",
        "fsharp" => "k=1 t=2,3,4,5 v=7 c=8,9 p=10,11,18,19 o=12 n=13 s=14,15,16,17",
        "conf" => "c=1 n=2,8 v=4,5 s=6 o=7 k=9",
        "ada" => "k=1 n=3 o=4 s=5,7 e=6,8,11 h=9 c=10",
        _ => "",
    }
}

/// (style number, its class) of every entry.
pub fn parse(map: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    map.split(' ').filter(|p| !p.is_empty()).flat_map(|part| {
        let class = part.chars().next().unwrap_or(' ');
        part.get(2..).unwrap_or("").split(',').filter_map(move |n| Some((n.parse().ok()?, class)))
    })
}
