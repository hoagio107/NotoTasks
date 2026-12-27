fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/notoplus-widget.rc");
    if let Err(err) = slint_build::compile("ui/widget.slint") {
        #[expect(
            clippy::panic,
            reason = "build script must fail fast if Slint UI fails to compile"
        )]
        {
            panic!("Failed compiling Slint UI: {err}");
        }
    }
    #[cfg(target_os = "windows")]
    {
        let _ = embed_resource::compile("assets/notoplus-widget.rc", embed_resource::NONE);
    }
}
