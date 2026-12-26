//! The languages Notepad colours: which files, which lexer, its keywords and how a comment is written.
mod keywords;
pub(super) mod styles;

use keywords as kw;
use std::path::Path;

pub(super) struct Lang {
    pub(super) name: &'static str,
    /// The lexer's name in `vendor/scintilla/catalogue.cxx`; "" = plain text.
    pub(super) lexer: &'static str,
    /// Extensions, and whole file names (they hold no dot in front), in lower case, parted by spaces.
    pub(super) files: &'static str,
    pub(super) line: &'static str,
    pub(super) block: (&'static str, &'static str),
    /// Keyword sets by the lexer's own numbers.
    pub(super) words: &'static [(usize, &'static str)],
    pub(super) props: &'static [(&'static str, &'static str)],
}

const NO: (&str, &str) = ("", "");
const C: (&str, &str) = ("/*", "*/");
const XML: (&str, &str) = ("<!--", "-->");
const TICKS: &[(&str, &str)] = &[("lexer.cpp.backquoted.strings", "1")];
const TRIPLE: &[(&str, &str)] = &[("lexer.cpp.triplequoted.strings", "1")];

macro_rules! langs {
    ($($name:literal $lexer:literal $files:literal $line:literal $block:expr, $words:expr, $props:expr;)*) => {
        pub(super) static LANGS: &[Lang] = &[$(Lang { name: $name, lexer: $lexer, files: $files, line: $line, block: $block, words: $words, props: $props }),*];
    };
}

// the first is plain text; the rest by name, as the language menu shows them
langs! {
    "" "" "txt log text nfo" "" NO, &[], &[];
    "Ada" "ada" "ada adb ads" "--" NO, &[(0, kw::ADA)], &[];
    "Assembly" "asm" "asm s inc" ";" NO, &[(0, kw::ASM), (2, kw::ASM_REGS)], &[];
    "AutoIt" "au3" "au3" ";" NO, &[(0, kw::AU3)], &[];
    "Batch" "batch" "bat cmd" "rem " NO, &[(0, kw::BATCH)], &[];
    "C" "cpp" "c h" "//" C, &[(0, kw::C), (1, kw::C_TYPES)], &[];
    "C#" "cpp" "cs csx" "//" C, &[(0, kw::CS), (1, kw::CS_TYPES)], TRIPLE;
    "C++" "cpp" "cpp cxx cc hpp hxx hh ino" "//" C, &[(0, kw::CPP), (1, kw::C_TYPES)], &[];
    "CMake" "cmake" "cmake cmakelists.txt" "#" NO, &[(0, kw::CMAKE)], &[];
    "Conf" "conf" "conf htaccess .htaccess" "#" NO, &[], &[];
    "CSS" "css" "css scss less" "" C, &[], &[("lexer.css.scss.language", "1")];
    "Dart" "dart" "dart" "//" C, &[(0, kw::DART), (3, kw::DART_TYPES)], &[];
    "Diff" "diff" "diff patch rej" "" NO, &[], &[];
    "Dockerfile" "bash" "dockerfile" "#" NO, &[(0, kw::DOCKER)], &[];
    "F#" "fsharp" "fs fsi fsx" "//" ("(*", "*)"), &[(0, kw::FSHARP)], &[];
    "Fortran" "fortran" "f90 f95 f03 f08 f for" "!" NO, &[(0, kw::FORTRAN)], &[];
    "Go" "cpp" "go" "//" C, &[(0, kw::GO), (1, kw::GO_TYPES)], TICKS;
    "Haskell" "haskell" "hs" "--" ("{-", "-}"), &[(0, kw::HASKELL)], &[];
    "HTML" "hypertext" "html htm xhtml vue svelte" "" XML, &[(1, kw::JS)], &[];
    "INI" "props" "ini inf cfg properties editorconfig .editorconfig gitconfig .gitconfig env .env" ";" NO, &[], &[];
    "Inno Setup" "inno" "iss isl" ";" NO, &[(0, kw::INNO_SECTIONS), (1, kw::INNO), (4, kw::PASCAL)], &[];
    "Java" "cpp" "java" "//" C, &[(0, kw::JAVA), (1, kw::JAVA_TYPES)], TRIPLE;
    "JavaScript" "cpp" "js mjs cjs jsx" "//" C, &[(0, kw::JS), (1, kw::JS_TYPES)], TICKS;
    "JSON" "json" "json jsonc json5 webmanifest ipynb geojson" "//" C, &[(0, "true false null")], &[("lexer.json.allow.comments", "1"), ("lexer.json.escape.sequence", "1")];
    "Julia" "julia" "jl" "#" ("#=", "=#"), &[(0, kw::JULIA)], &[];
    "Kotlin" "cpp" "kt kts gradle" "//" C, &[(0, kw::KOTLIN), (1, kw::KOTLIN_TYPES)], TRIPLE;
    "LaTeX" "latex" "tex sty cls bib" "%" NO, &[], &[];
    "Lua" "lua" "lua" "--" ("--[[", "]]"), &[(0, kw::LUA), (1, kw::LUA_LIB)], &[];
    "Makefile" "makefile" "mak mk makefile gnumakefile" "#" NO, &[], &[];
    "Markdown" "markdown" "md markdown mdx" "" XML, &[], &[];
    "MATLAB" "matlab" "m" "%" NO, &[(0, kw::MATLAB)], &[];
    "NSIS" "nsis" "nsi nsh" ";" C, &[], &[];
    "Pascal" "pascal" "pas pp dpr lpr" "//" ("{", "}"), &[(0, kw::PASCAL)], &[];
    "Perl" "perl" "pl pm" "#" NO, &[(0, kw::PERL)], &[];
    "PHP" "hypertext" "php phtml" "//" C, &[(1, kw::JS), (4, kw::PHP)], &[];
    "PowerShell" "powershell" "ps1 psm1 psd1" "#" ("<#", "#>"), &[(0, kw::POWERSHELL), (1, kw::CMDLETS)], &[];
    "Python" "python" "py pyw pyi" "#" NO, &[(0, kw::PYTHON), (1, kw::PYTHON_LIB)], &[];
    "R" "r" "r rmd" "#" NO, &[(0, kw::R)], &[];
    "Registry" "registry" "reg" ";" NO, &[], &[];
    "Ruby" "ruby" "rb rake gemspec gemfile rakefile" "#" NO, &[(0, kw::RUBY)], &[];
    "Rust" "rust" "rs" "//" C, &[(0, kw::RUST), (1, kw::RUST_TYPES)], &[];
    "Shell" "bash" "sh bash zsh .bashrc .profile" "#" NO, &[(0, kw::BASH)], &[];
    "SQL" "sql" "sql" "--" C, &[(0, kw::SQL), (1, kw::SQL_TYPES)], &[("lexer.sql.backticks.identifier", "1")];
    "Swift" "cpp" "swift" "//" C, &[(0, kw::SWIFT), (1, kw::SWIFT_TYPES)], TRIPLE;
    "T-SQL" "mssql" "tsql" "--" C, &[(0, kw::SQL), (1, kw::SQL_TYPES)], &[];
    "Tcl" "tcl" "tcl tk" "#" NO, &[(0, kw::TCL)], &[];
    "TOML" "toml" "toml cargo.lock" "#" NO, &[(0, "true false inf nan")], &[];
    "TypeScript" "cpp" "ts tsx mts cts" "//" C, &[(0, kw::TS), (1, kw::JS_TYPES)], TICKS;
    "Visual Basic" "vb" "vb vbs bas frm" "'" NO, &[(0, kw::VB)], &[];
    "XML" "xml" "xml xsd xsl xslt svg xaml csproj vcxproj props targets manifest config resx rss plist wsdl" "" XML, &[], &[];
    "YAML" "yaml" "yaml yml" "#" NO, &[(0, "true false yes no null")], &[];
    "Zig" "zig" "zig zon" "//" NO, &[(0, kw::ZIG), (3, kw::ZIG_TYPES)], &[];
}

/// Set for every lexer; the ones that do not know a property pass over it.
pub(super) const PROPS: &[(&str, &str)] = &[
    ("fold", "1"), ("fold.compact", "0"), ("fold.comment", "1"), ("fold.html", "1"), ("fold.preprocessor", "1"), ("fold.quotes.python", "1"),
    ("lexer.cpp.track.preprocessor", "0"), ("styling.within.preprocessor", "1"),
];

/// The language of a file by its name, else by its first line; 0 = plain text.
pub(super) fn detect(path: Option<&Path>, head: &str) -> usize {
    let name = path.and_then(Path::file_name).map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let find = |wanted: &str| LANGS.iter().position(|l| !wanted.is_empty() && l.files.split(' ').any(|f| f == wanted));
    // the whole name first: CMakeLists.txt is not a plain text
    if let Some(i) = find(&name).or_else(|| find(ext)) {
        return i;
    }
    let first = head.lines().next().unwrap_or("").trim_start_matches('\u{feff}').trim().to_lowercase();
    let named = |n: &str| LANGS.iter().position(|l| l.name == n).unwrap_or(0);
    if let Some(run) = first.strip_prefix("#!") {
        for (part, n) in [("python", "Python"), ("node", "JavaScript"), ("perl", "Perl"), ("ruby", "Ruby"), ("lua", "Lua"), ("pwsh", "PowerShell"), ("sh", "Shell")] {
            if run.contains(part) {
                return named(n);
            }
        }
    }
    for (start, n) in [("<?xml", "XML"), ("<!doctype html", "HTML"), ("<html", "HTML"), ("<?php", "PHP"), ("windows registry editor", "Registry"), ("diff --git", "Diff")] {
        if first.starts_with(start) {
            return named(n);
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(path: &str, head: &str) -> &'static str {
        LANGS[detect((!path.is_empty()).then(|| Path::new(path)), head)].name
    }

    #[test]
    fn files_get_their_language() {
        for (path, lang) in [
            ("a.rs", "Rust"), ("B.PY", "Python"), ("notes.txt", ""), ("CMakeLists.txt", "CMake"), ("Makefile", "Makefile"), ("Dockerfile", "Dockerfile"),
            ("x.tar.json", "JSON"), ("noext", ""), ("app.config", "XML"), ("Cargo.lock", "TOML"),
        ] {
            assert_eq!(name(path, ""), lang, "{path}");
        }
        assert_eq!(name("", "#!/usr/bin/env python3\nx"), "Python");
        assert_eq!(name("run", "#!/bin/bash"), "Shell");
        assert_eq!(name("", "<?xml version='1.0'?>"), "XML");
        assert_eq!(name("a.txt", "<?xml version='1.0'?>"), "", "the name of the file goes first");
    }

    #[test]
    fn languages_are_sorted_and_no_file_belongs_to_two() {
        let names: Vec<String> = LANGS[1..].iter().map(|l| l.name.to_lowercase()).collect();
        assert!(names.is_sorted(), "{names:?}");
        let mut files: Vec<&str> = LANGS.iter().flat_map(|l| l.files.split(' ')).collect();
        files.sort_unstable();
        assert!(files.windows(2).all(|p| p[0] != p[1]), "{files:?}");
    }

    #[test]
    fn every_language_has_a_built_in_lexer_and_colours() {
        use crate::{gui::*, sci};
        let e = sci::create(HWND_MESSAGE, 1);
        for l in LANGS {
            assert!(sci::set_lexer(e, l.lexer), "no lexer {}", l.lexer);
            assert_eq!(l.lexer.is_empty(), styles::of(l.lexer).is_empty(), "{}", l.lexer);
        }
        assert!(!sci::set_lexer(e, "nonsense"));
        unsafe { DestroyWindow(e) };
    }
}
