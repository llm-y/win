fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=icons");
    embed_resource::compile("app.rc", embed_resource::NONE).manifest_required().unwrap();
    // Optional graphics DLLs, absent on some WinPE and Server Core images: loaded on first use so the other tools still start.
    // mfplay.dll is not linked at all: player.rs looks up MFPCreateMediaPlayer when the player opens.
    for dll in ["d2d1", "dwrite"] {
        println!("cargo:rustc-link-arg=/DELAYLOAD:{dll}.dll");
    }
    println!("cargo:rustc-link-arg=delayimp.lib");
    scintilla();
}

/// Notepad's text box (see vendor/scintilla/README.md), as a static library.
fn scintilla() {
    let root = std::path::Path::new("../../vendor/scintilla");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = vec![root.join("catalogue.cxx")];
    for dir in ["src", "win32", "lexlib", "lexers"] {
        let list = std::fs::read_dir(root.join(dir)).unwrap().map(|e| e.unwrap().path());
        files.extend(list.filter(|p| p.extension().is_some_and(|e| e == "cxx")));
    }
    files.sort();
    let mut c = cc::Build::new();
    c.cpp(true).std("c++20").warnings(false).files(files);
    for dir in ["include", "src", "win32", "lexlib"] {
        c.include(root.join(dir));
    }
    // small rather than fast: the text box waits for people, and every byte is in the installer. NDEBUG in debug builds too:
    // Rust links the release C++ runtime always
    c.define("NDEBUG", None).define("UNICODE", None).define("_UNICODE", None).opt_level_str("s");
    c.flag_if_supported("/EHsc").flag_if_supported("/utf-8").flag_if_supported("/bigobj");
    c.compile("scintilla");
    for lib in ["gdi32", "user32", "imm32", "ole32", "oleaut32", "uuid", "advapi32"] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
