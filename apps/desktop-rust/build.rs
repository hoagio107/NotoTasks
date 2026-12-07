fn main() {
    #[cfg(target_os = "windows")]
    {
        let _ = embed_resource::compile("assets/notoplus-desktop.rc", embed_resource::NONE);
    }
}
