//! Clean-room task attachment classification, visual badge styling, filename sanitization,
//! and vault storage path validation (SSOT shared by Desktop, Widget, Smooth, and Android).

use crate::models::AttachmentRecord;

/// Hard maximum size per single task attachment (25 MiB).
pub const MAX_ATTACHMENT_BYTES: u64 = 25 * 1024 * 1024;

/// Maximum attachments allowed on a single task to prevent snapshot bloat.
pub const MAX_ATTACHMENTS_PER_TASK: usize = 32;

/// Semantic file category for attachment rendering & badge icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentFileKind {
    Image,
    Video,
    Audio,
    Pdf,
    Doc,
    Sheet,
    Slides,
    Archive,
    Code,
    Data,
    Text,
    Executable,
    Generic,
}

impl AttachmentFileKind {
    /// Returns `true` for visual media types that should display a cropped thumbnail when cached.
    #[must_use]
    pub const fn is_visual_media(self) -> bool {
        matches!(self, Self::Image | Self::Video)
    }

    /// Stable wire tag used by FFI / cross-surface serialization.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Pdf => "pdf",
            Self::Doc => "doc",
            Self::Sheet => "sheet",
            Self::Slides => "slides",
            Self::Archive => "archive",
            Self::Code => "code",
            Self::Data => "data",
            Self::Text => "text",
            Self::Executable => "executable",
            Self::Generic => "generic",
        }
    }
}

/// Visual badge specification for rendering a file-type icon when no media thumbnail is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentBadgeSpec {
    pub kind: AttachmentFileKind,
    /// Short uppercase label (`<= 4` ASCII chars, e.g. `"PDF"`, `"DOC"`, `"RS"`, `"ZIP"`).
    pub short_label: String,
    /// Vivid 24-bit RGB accent color (`0xRRGGBB`) distinct per file category/language.
    pub accent_rgb: u32,
}

/// Extracts a safe lowercase ASCII alphanumeric extension (up to 10 chars, no leading dot).
#[must_use]
pub fn safe_extension(name: &str) -> String {
    let trimmed = name.trim();
    let Some((_, raw_ext)) = trimmed.rsplit_once('.') else {
        return String::new();
    };
    let clean: String = raw_ext
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(10)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    clean
}

/// Sanitizes an arbitrary display filename into a safe single-component filename without path separators.
#[must_use]
pub fn sanitize_attachment_filename(raw: &str) -> String {
    let tail = raw.rsplit(['/', '\\']).next().unwrap_or(raw).trim();
    let filtered: String = tail
        .chars()
        .filter(|&c| {
            !c.is_control() && !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
        .collect();
    let no_leading_dots = filtered.trim_start_matches('.').trim();
    if no_leading_dots.is_empty() {
        return "attachment.bin".to_string();
    }
    let truncated: String = no_leading_dots.chars().take(120).collect();
    let final_name = truncated.trim_end_matches([' ', '.']);
    if final_name.is_empty() {
        "attachment.bin".to_string()
    } else {
        final_name.to_string()
    }
}

/// Validates an `attachment_id` is strictly `[A-Za-z0-9_-]{1,64}` (no path traversal or NUL)
/// and returns its deterministic vault/cloud storage filename (`<id>.<ext>` or `<id>`).
#[must_use]
pub fn vault_storage_filename(attachment_id: &str, name: &str) -> Option<String> {
    let id = attachment_id.trim();
    if id.is_empty()
        || id.len() > 64
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return None;
    }
    let ext = safe_extension(name);
    if ext.is_empty() {
        Some(id.to_string())
    } else {
        Some(format!("{id}.{ext}"))
    }
}

/// Classifies an attachment by extension first, then falls back to its MIME type.
#[must_use]
pub fn classify_attachment(name: &str, mime_type: &str) -> AttachmentFileKind {
    let ext = safe_extension(name);
    if let Some(kind) = classify_extension(&ext) {
        return kind;
    }
    let mime = mime_type.trim().to_ascii_lowercase();
    if mime.starts_with("image/") {
        AttachmentFileKind::Image
    } else if mime.starts_with("video/") {
        AttachmentFileKind::Video
    } else if mime.starts_with("audio/") {
        AttachmentFileKind::Audio
    } else if mime == "application/pdf" {
        AttachmentFileKind::Pdf
    } else if mime.contains("word") || mime.contains("opendocument.text") {
        AttachmentFileKind::Doc
    } else if mime.contains("spreadsheet") || mime.contains("excel") || mime == "text/csv" {
        AttachmentFileKind::Sheet
    } else if mime.contains("presentation") || mime.contains("powerpoint") {
        AttachmentFileKind::Slides
    } else if mime.contains("zip")
        || mime.contains("compressed")
        || mime.contains("tar")
        || mime.contains("rar")
        || mime.contains("7z")
    {
        AttachmentFileKind::Archive
    } else if mime == "application/json" || mime.contains("xml") || mime.contains("yaml") {
        AttachmentFileKind::Data
    } else if mime.starts_with("text/") {
        AttachmentFileKind::Text
    } else {
        AttachmentFileKind::Generic
    }
}

fn classify_extension(ext: &str) -> Option<AttachmentFileKind> {
    match ext {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" | "tif" | "tiff" | "heic"
        | "heif" | "avif" | "svg" | "psd" | "ai" => Some(AttachmentFileKind::Image),
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "flv" | "m4v" | "3gp" => {
            Some(AttachmentFileKind::Video)
        }
        "mp3" | "wav" | "flac" | "ogg" | "oga" | "m4a" | "aac" | "wma" | "opus" | "amr" | "mid"
        | "midi" => Some(AttachmentFileKind::Audio),
        "pdf" => Some(AttachmentFileKind::Pdf),
        "doc" | "docx" | "docm" | "odt" | "rtf" | "pages" => Some(AttachmentFileKind::Doc),
        "xls" | "xlsx" | "xlsm" | "xlsb" | "ods" | "csv" | "tsv" | "numbers" => {
            Some(AttachmentFileKind::Sheet)
        }
        "ppt" | "pptx" | "pptm" | "odp" | "key" => Some(AttachmentFileKind::Slides),
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "cab" | "iso" => {
            Some(AttachmentFileKind::Archive)
        }
        "rs" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "py" | "pyw" | "kt" | "kts"
        | "java" | "go" | "c" | "h" | "cpp" | "cc" | "hpp" | "cs" | "swift" | "dart" | "rb"
        | "php" | "lua" | "r" | "html" | "htm" | "css" | "scss" | "vue" | "svelte" | "sql"
        | "sh" | "bash" | "zsh" | "ps1" | "bat" | "cmd" => Some(AttachmentFileKind::Code),
        "json" | "jsonc" | "yaml" | "yml" | "toml" | "xml" | "ini" | "cfg" | "conf" | "env"
        | "db" | "sqlite" => Some(AttachmentFileKind::Data),
        "txt" | "md" | "markdown" | "log" | "rst" | "srt" | "vtt" | "epub" => {
            Some(AttachmentFileKind::Text)
        }
        "exe" | "msi" | "msix" | "apk" | "aab" | "dmg" | "deb" | "rpm" => {
            Some(AttachmentFileKind::Executable)
        }
        _ => None,
    }
}

/// Computes the visual badge spec (category, short uppercase label, and signature RGB accent color).
#[must_use]
pub fn attachment_badge_spec(name: &str, mime_type: &str) -> AttachmentBadgeSpec {
    let ext = safe_extension(name);
    let kind = classify_attachment(name, mime_type);
    let (label, color) = match ext.as_str() {
        "pdf" => ("PDF".to_string(), 0xE5_484D),
        "doc" | "docx" | "docm" | "odt" | "pages" => ("DOC".to_string(), 0x2B_7DE9),
        "xls" | "xlsx" | "xlsm" | "xlsb" | "ods" | "numbers" => ("XLS".to_string(), 0x22_A06B),
        "csv" | "tsv" => ("CSV".to_string(), 0x16_A34A),
        "ppt" | "pptx" | "pptm" | "odp" | "key" => ("PPT".to_string(), 0xEA_6A20),
        "zip" | "jar" => ("ZIP".to_string(), 0xB0_8655),
        "rar" => ("RAR".to_string(), 0x8F_6FD4),
        "7z" => ("7Z".to_string(), 0x5E_7185),
        "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" => ("TAR".to_string(), 0x4E_9A86),
        "rs" => ("RS".to_string(), 0xC8_5832),
        "py" | "pyw" => ("PY".to_string(), 0x35_72A5),
        "js" | "mjs" | "cjs" => ("JS".to_string(), 0xD4_A110),
        "ts" => ("TS".to_string(), 0x31_78C6),
        "tsx" => ("TSX".to_string(), 0x24_92B8),
        "jsx" => ("JSX".to_string(), 0x24_92B8),
        "kt" | "kts" => ("KT".to_string(), 0x90_54DC),
        "java" => ("JAV".to_string(), 0xC9_493F),
        "go" => ("GO".to_string(), 0x00_ADD8),
        "cpp" | "cc" | "cxx" => ("C++".to_string(), 0x3B_6EA5),
        "cs" => ("C#".to_string(), 0x7A_44A8),
        "html" | "htm" => ("HTM".to_string(), 0xE3_5F2B),
        "css" | "scss" => ("CSS".to_string(), 0x6F_4BC2),
        "sql" => ("SQL".to_string(), 0x2D_7294),
        "sh" | "bash" | "zsh" => ("SH".to_string(), 0x31_9154),
        "ps1" | "bat" | "cmd" => ("PS".to_string(), 0x25_65B0),
        "json" | "jsonc" => ("{}".to_string(), 0x0D_9488),
        "yaml" | "yml" => ("YML".to_string(), 0xBE_4A62),
        "toml" => ("TML".to_string(), 0x93_6040),
        "xml" => ("XML".to_string(), 0x93_4682),
        "md" | "markdown" => ("MD".to_string(), 0x4F_7DF3),
        "txt" | "rtf" | "log" => ("TXT".to_string(), 0x64_748B),
        "apk" | "aab" => ("APK".to_string(), 0x3D_BC67),
        "exe" | "msi" | "msix" => ("APP".to_string(), 0x52_688F),
        _ => default_badge_for_kind(kind, &ext),
    };
    AttachmentBadgeSpec {
        kind,
        short_label: label,
        accent_rgb: color,
    }
}

fn default_badge_for_kind(kind: AttachmentFileKind, ext: &str) -> (String, u32) {
    let fallback_label = if !ext.is_empty() && ext.len() <= 3 {
        ext.to_ascii_uppercase()
    } else {
        match kind {
            AttachmentFileKind::Image => "IMG".to_string(),
            AttachmentFileKind::Video => "VID".to_string(),
            AttachmentFileKind::Audio => "AUD".to_string(),
            AttachmentFileKind::Pdf => "PDF".to_string(),
            AttachmentFileKind::Doc => "DOC".to_string(),
            AttachmentFileKind::Sheet => "XLS".to_string(),
            AttachmentFileKind::Slides => "PPT".to_string(),
            AttachmentFileKind::Archive => "ZIP".to_string(),
            AttachmentFileKind::Code => "<>".to_string(),
            AttachmentFileKind::Data => "DAT".to_string(),
            AttachmentFileKind::Text => "TXT".to_string(),
            AttachmentFileKind::Executable => "APP".to_string(),
            AttachmentFileKind::Generic => "FILE".to_string(),
        }
    };
    let color = match kind {
        AttachmentFileKind::Image => 0x0E_A5E9,
        AttachmentFileKind::Video => 0xE1_1D48,
        AttachmentFileKind::Audio => 0x8B_5CF6,
        AttachmentFileKind::Pdf => 0xE5_484D,
        AttachmentFileKind::Doc => 0x2B_7DE9,
        AttachmentFileKind::Sheet => 0x22_A06B,
        AttachmentFileKind::Slides => 0xEA_6A20,
        AttachmentFileKind::Archive => 0xB0_8655,
        AttachmentFileKind::Code => 0x54_6EB0,
        AttachmentFileKind::Data => 0x0D_9488,
        AttachmentFileKind::Text => 0x64_748B,
        AttachmentFileKind::Executable => 0x52_688F,
        AttachmentFileKind::Generic => 0x6B_7280,
    };
    (fallback_label, color)
}

/// Maps a filename extension to a standard MIME type.
#[must_use]
pub fn mime_type_for_filename(name: &str) -> &'static str {
    match safe_extension(name).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "heic" | "heif" => "image/heic",
        "avif" => "image/avif",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "ogg" | "oga" => "audio/ogg",
        "flac" => "audio/flac",
        "aac" => "audio/aac",
        "opus" => "audio/opus",
        "pdf" => "application/pdf",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "csv" => "text/csv",
        "txt" | "log" => "text/plain",
        "md" | "markdown" => "text/markdown",
        "json" => "application/json",
        "xml" => "application/xml",
        "html" | "htm" => "text/html",
        "zip" => "application/zip",
        "rar" => "application/vnd.rar",
        "7z" => "application/x-7z-compressed",
        "gz" | "tgz" => "application/gzip",
        "apk" => "application/vnd.android.package-archive",
        _ => "application/octet-stream",
    }
}

/// Formats a byte size cleanly for UI rows (`"512 B"`, `"14.2 KB"`, `"2.4 MB"`).
#[must_use]
pub fn format_file_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "Attachment sizes are capped at 25 MiB so f64 precision is exact"
    )]
    let f = bytes as f64;
    if bytes < 1024 * 1024 {
        format!("{:.1} KB", f / KB)
    } else {
        format!("{:.1} MB", f / MB)
    }
}

/// Returns `Some("+N")` when a task has more than 1 attachment (e.g. `3 -> Some("+2")`).
#[must_use]
pub fn extra_attachments_badge(total_count: usize) -> Option<String> {
    (total_count > 1).then(|| format!("+{}", total_count - 1))
}

/// Picks the primary attachment to preview at the end of a task list row.
/// Prefers the first visual media (image/video) attachment if one exists, otherwise the first attachment.
#[must_use]
pub fn primary_preview_attachment(attachments: &[AttachmentRecord]) -> Option<&AttachmentRecord> {
    attachments
        .iter()
        .find(|a| classify_attachment(&a.name, &a.mime_type).is_visual_media())
        .or_else(|| attachments.first())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_extensions_and_mime_fallbacks() {
        assert_eq!(
            classify_attachment("photo.JPG", "application/octet-stream"),
            AttachmentFileKind::Image
        );
        assert_eq!(
            classify_attachment("clip.mp4", ""),
            AttachmentFileKind::Video
        );
        assert_eq!(
            classify_attachment("invoice.pdf", ""),
            AttachmentFileKind::Pdf
        );
        assert_eq!(
            classify_attachment("budget.xlsx", ""),
            AttachmentFileKind::Sheet
        );
        assert_eq!(
            classify_attachment("noext", "image/webp"),
            AttachmentFileKind::Image
        );
        assert_eq!(
            classify_attachment("archive.rar", ""),
            AttachmentFileKind::Archive
        );
        assert_eq!(classify_attachment("main.rs", ""), AttachmentFileKind::Code);
        assert_eq!(
            classify_attachment("mystery.zzz", ""),
            AttachmentFileKind::Generic
        );
    }

    #[test]
    fn sanitize_filename_blocks_traversal_and_control_chars() {
        assert_eq!(sanitize_attachment_filename("../../etc/passwd"), "passwd");
        assert_eq!(
            sanitize_attachment_filename("C:\\Users\\test\\report:2026?.pdf"),
            "report2026.pdf"
        );
        assert_eq!(sanitize_attachment_filename("..."), "attachment.bin");
        assert_eq!(sanitize_attachment_filename("   "), "attachment.bin");
    }

    #[test]
    fn vault_storage_filename_rejects_traversal_ids() {
        assert_eq!(
            vault_storage_filename("att_123-abc", "Screenshot 2026.PNG").as_deref(),
            Some("att_123-abc.png")
        );
        assert_eq!(vault_storage_filename("../evil", "a.png"), None);
        assert_eq!(vault_storage_filename("a/b", "a.png"), None);
        assert_eq!(vault_storage_filename("", "a.png"), None);
    }

    #[test]
    fn extra_badge_and_primary_preview_prefer_visual_media() {
        assert_eq!(extra_attachments_badge(0), None);
        assert_eq!(extra_attachments_badge(1), None);
        assert_eq!(extra_attachments_badge(2).as_deref(), Some("+1"));
        assert_eq!(extra_attachments_badge(4).as_deref(), Some("+3"));

        let list = vec![
            AttachmentRecord {
                id: "1".into(),
                name: "spec.pdf".into(),
                mime_type: "application/pdf".into(),
                ..AttachmentRecord::default()
            },
            AttachmentRecord {
                id: "2".into(),
                name: "mockup.png".into(),
                mime_type: "image/png".into(),
                ..AttachmentRecord::default()
            },
        ];
        assert_eq!(
            primary_preview_attachment(&list).map(|a| a.id.as_str()),
            Some("2")
        );
    }
}
