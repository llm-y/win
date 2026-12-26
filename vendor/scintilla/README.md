# Scintilla and Lexilla

The text box of Winy Notepad (`plugins/wintools/src/sci/`), the same editing engine that Notepad++ uses. By Neil Hodgson and
contributors, <https://www.scintilla.org>; the license (`LICENSE-scintilla.txt`, `LICENSE-lexilla.txt`) asks to keep its notice.

Built by `plugins/wintools/build.rs` as a static library: no DLL is shipped or loaded.

| Here | From | Archive, SHA-256 |
|---|---|---|
| `include/`, `src/`, `win32/` | Scintilla 5.7.0, unchanged; `win32/ScintillaDLL.cxx` (the DLL's own part) left out | `scintilla570.zip`, `cc9a20bb7ce9fdd8f4ef32a7ba69fa252fcab47f80a149acaa4f5dd597ea1d01` |
| `lexlib/`, `lexers/`, `include/SciLexer.h`, `include/Lexilla.h` | Lexilla 5.6.0, unchanged; only the lexers Notepad offers | `lexilla560.zip`, `25a093ead6b57eb0babbc0b6726e2b6919b1449441a86c476184ee1d24ecd730` |
| `catalogue.cxx` | ours | in place of Lexilla's `src/Lexilla.cxx`, which names every lexer |

A new language: copy its `Lex*.cxx`, name its module in `catalogue.cxx`, give its style numbers a meaning in
`plugins/wintools/src/notepad/lang/styles.rs` and add the row in `lang/mod.rs`. The tests there check that the three agree.
