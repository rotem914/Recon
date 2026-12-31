fn main() {
    // Windows' N and KN editions ship without Media Foundation, and a program that imports it
    // the ordinary way does not start there at all, the still capture and the viewer with it.
    // Delay-loaded, the three are looked for only at the first call, which `video::media`
    // makes only once it has found all three (plans/2026-09-21-screen-recording-plan.md, S5.1).
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        for part in ["mfplat.dll", "mfreadwrite.dll", "mf.dll"] {
            println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{part}");
        }
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
        // The linker warns of each one a program never calls.
        println!("cargo:rustc-link-arg-bins=/IGNORE:4199");
    }
    tauri_build::build()
}
