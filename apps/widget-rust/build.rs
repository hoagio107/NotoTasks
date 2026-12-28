fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/notoplus-widget.rc");
    #[cfg(target_os = "windows")]
    {
        let _ = embed_resource::compile("assets/notoplus-widget.rc", embed_resource::NONE);
    }
}
