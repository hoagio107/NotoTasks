use crate::error::PlatformResult;
use std::path::{Path, PathBuf};

/// Opens a native OS folder selection dialog for choosing the Local Vault directory.
///
/// # Errors
/// Returns `PlatformError` only if spawning or communicating with the OS dialog fails.
pub fn pick_vault_folder(
    title: &str,
    initial_dir: Option<&Path>,
) -> PlatformResult<Option<PathBuf>> {
    #[cfg(not(target_os = "android"))]
    {
        let mut dialog = rfd::FileDialog::new().set_title(title);
        if let Some(dir) = initial_dir.filter(|p| p.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        Ok(dialog.pick_folder())
    }
    #[cfg(target_os = "android")]
    {
        let _ = (title, initial_dir);
        Ok(None)
    }
}

/// Opens a native OS file picker for selecting one or more task attachments (any file type).
///
/// # Errors
/// Returns `PlatformError` only if spawning or communicating with the OS dialog fails.
pub fn pick_attachment_files(
    title: &str,
    initial_dir: Option<&Path>,
) -> PlatformResult<Vec<PathBuf>> {
    #[cfg(not(target_os = "android"))]
    {
        let mut dialog = rfd::FileDialog::new()
            .set_title(title)
            .add_filter("All Files", &["*"])
            .add_filter(
                "Images & Media",
                &[
                    "png", "jpg", "jpeg", "webp", "gif", "bmp", "mp4", "mov", "mkv", "mp3", "wav",
                    "m4a",
                ],
            )
            .add_filter(
                "Documents",
                &[
                    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md", "csv", "zip",
                    "rar", "7z",
                ],
            );
        if let Some(dir) = initial_dir.filter(|p| p.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        Ok(dialog.pick_files().unwrap_or_default())
    }
    #[cfg(target_os = "android")]
    {
        let _ = (title, initial_dir);
        Ok(Vec::new())
    }
}

/// Opens a native OS file picker for selecting an image, audio, or document attachment.
///
/// # Errors
/// Returns `PlatformError` only if spawning or communicating with the OS dialog fails.
pub fn pick_attachment_file(
    title: &str,
    initial_dir: Option<&Path>,
) -> PlatformResult<Option<PathBuf>> {
    #[cfg(not(target_os = "android"))]
    {
        let mut dialog = rfd::FileDialog::new().set_title(title).add_filter(
            "Attachments",
            &[
                "png", "jpg", "jpeg", "webp", "gif", "svg", "pdf", "md", "txt", "mp3", "wav", "m4a",
            ],
        );
        if let Some(dir) = initial_dir.filter(|p| p.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        Ok(dialog.pick_file())
    }
    #[cfg(target_os = "android")]
    {
        let _ = (title, initial_dir);
        Ok(None)
    }
}

/// Opens a native OS save-file dialog for exporting a note document.
///
/// # Errors
/// Returns `PlatformError` only if spawning or communicating with the OS dialog fails.
pub fn pick_export_save_file(
    title: &str,
    default_name: &str,
    ext_filter_label: &str,
    extensions: &[&str],
) -> PlatformResult<Option<PathBuf>> {
    #[cfg(not(target_os = "android"))]
    {
        let mut dialog = rfd::FileDialog::new()
            .set_title(title)
            .set_file_name(default_name);
        if !extensions.is_empty() {
            dialog = dialog.add_filter(ext_filter_label, extensions);
        }
        Ok(dialog.save_file())
    }
    #[cfg(target_os = "android")]
    {
        let _ = (title, default_name, ext_filter_label, extensions);
        Ok(None)
    }
}
