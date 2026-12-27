fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/notoplus-tasks.rc");
    #[cfg(target_os = "windows")]
    {
        let _ = embed_resource::compile("assets/notoplus-tasks.rc", embed_resource::NONE);
    }
}
