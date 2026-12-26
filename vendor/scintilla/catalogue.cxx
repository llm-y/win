// The lexers Winy Notepad is built with, and only those. Takes the place of Lexilla's src/Lexilla.cxx, which names all 140.
#include <string_view>

#include "ILexer.h"
#include "LexerModule.h"

using namespace Lexilla;

extern const LexerModule lmAda, lmAsm, lmAU3, lmBash, lmBatch, lmCmake, lmConf, lmCPP, lmCss, lmDart, lmDiff, lmFortran, lmFSharp, lmHaskell,
	lmHTML, lmXML, lmInno, lmJSON, lmJulia, lmLatex, lmLua, lmMake, lmMarkdown, lmMatlab, lmMSSQL, lmNsis, lmPascal, lmPerl,
	lmPowerShell, lmProps, lmPython, lmR, lmRegistry, lmRuby, lmRust, lmSQL, lmTCL, lmTOML, lmVB, lmYAML, lmZig;

// A new lexer by its name, for SCI_SETILEXER; the editor owns it. Null when there is none of that name.
extern "C" Scintilla::ILexer5 *winy_lexer(const char *name, size_t length) {
	static constexpr const LexerModule *all[] = {
		&lmAda, &lmAsm, &lmAU3, &lmBash, &lmBatch, &lmCmake, &lmConf, &lmCPP, &lmCss, &lmDart, &lmDiff, &lmFortran, &lmFSharp, &lmHaskell,
		&lmHTML, &lmXML, &lmInno, &lmJSON, &lmJulia, &lmLatex, &lmLua, &lmMake, &lmMarkdown, &lmMatlab, &lmMSSQL, &lmNsis, &lmPascal, &lmPerl,
		&lmPowerShell, &lmProps, &lmPython, &lmR, &lmRegistry, &lmRuby, &lmRust, &lmSQL, &lmTCL, &lmTOML, &lmVB, &lmYAML, &lmZig,
	};
	const std::string_view wanted(name, length);
	for (const LexerModule *m : all) {
		if (wanted == m->languageName)
			return m->Create();
	}
	return nullptr;
}
