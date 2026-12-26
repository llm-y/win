// The lexers Winypad is built with, and only those. Takes the place of Lexilla's src/Lexilla.cxx, which names all 140.
#include <initializer_list>
#include <string>
#include <string_view>

#include "ILexer.h"
#include "LexerModule.h"
#include "CaseConvert.h"

using namespace Lexilla;

extern const LexerModule lmAda, lmAsm, lmAU3, lmBash, lmBatch, lmCmake, lmConf, lmCPP, lmCss, lmDart, lmDiff, lmFortran, lmFSharp, lmHaskell,
	lmHTML, lmXML, lmInno, lmJSON, lmJulia, lmLatex, lmLua, lmMake, lmMarkdown, lmMatlab, lmMSSQL, lmNsis, lmPascal, lmPerl,
	lmPowerShell, lmProps, lmPython, lmR, lmRegistry, lmRuby, lmRust, lmSQL, lmTCL, lmTOML, lmVB, lmYAML, lmZig;

// Scintilla fills its three tables of letter cases when each is first asked for, with no lock: two boxes in two threads (the
// search in folders has its own) could then read a table half made. Called once, before there is any box.
extern "C" void winy_ready() {
	using namespace Scintilla::Internal;
	for (const CaseConversion c : { CaseConversion::fold, CaseConversion::upper, CaseConversion::lower })
		ConverterFor(c);
}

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
