fn main() {
    println!("cargo:rerun-if-changed=../tasks-desktop/assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/nototasks-d2d.rc");
    #[cfg(target_os = "windows")]
    {
        let _ = embed_resource::compile("assets/nototasks-d2d.rc", embed_resource::NONE);
    }
}
