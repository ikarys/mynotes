use serde::Serialize;
use std::path::Path;

pub const MAX_TEXT_BYTES: usize = 5 * 1024 * 1024;

pub fn decode_text(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_TEXT_BYTES {
        return Err("File is larger than 5 MB".to_string());
    }

    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text =
        String::from_utf8(bytes.to_vec()).map_err(|_| "File is not UTF-8 text".to_string())?;
    Ok(text.replace("\r\n", "\n"))
}

fn is_markdown_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "md" | "markdown"))
        .unwrap_or(false)
}

// Guards the save-dialog name: it is derived from note content, so a hostile
// name must not carry path separators or Windows-reserved device names.
pub fn sanitize_file_name(name: &str) -> String {
    let filtered: String = name
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '?' | '*') && !c.is_control())
        .collect();

    let trimmed = filtered.trim_matches(|c: char| c == ' ' || c == '.');
    let mut result: String = trimmed.chars().take(80).collect();

    if result.is_empty() {
        return "note".to_string();
    }

    if is_windows_reserved(&result) {
        result = format!("_{}", result);
        result = result.chars().take(80).collect();
    }

    result
}

fn is_windows_reserved(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let base = lower.split('.').next().unwrap_or("");

    matches!(base, "con" | "prn" | "aux" | "nul")
        || ((base.starts_with("com") || base.starts_with("lpt"))
            && base.len() == 4
            && base.as_bytes()[3].is_ascii_digit())
}

#[derive(Serialize)]
pub struct OpenedFile {
    pub name: String,
    pub markdown: bool,
    pub text: String,
}

#[tauri::command]
pub fn save_text(name: String, markdown: String, plain: String) -> Result<bool, String> {
    // The path comes only from the native dialog, the webview never chooses where to write.
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("{}.md", sanitize_file_name(&name)))
        .add_filter("Markdown", &["md", "markdown"])
        .add_filter("Text", &["txt"])
        .save_file()
    else {
        return Ok(false);
    };

    let content = if is_markdown_ext(&path) {
        markdown
    } else {
        plain
    };
    std::fs::write(path, content).map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub fn open_text_file() -> Result<Option<OpenedFile>, String> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("Text files", &["md", "markdown", "txt"])
        .pick_file()
    else {
        return Ok(None);
    };

    let metadata = std::fs::metadata(&path).map_err(|e| e.to_string())?;
    if metadata.len() > MAX_TEXT_BYTES as u64 {
        return Err("File is larger than 5 MB".to_string());
    }

    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let text = decode_text(&bytes)?;
    let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| "note".to_string());

    Ok(Some(OpenedFile {
        name,
        markdown: is_markdown_ext(&path),
        text,
    }))
}

#[tauri::command]
pub fn open_data_dir(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    use tauri_plugin_opener::OpenerExt;

    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|e| e.to_string())
}

fn dir_size(path: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let entries = match std::fs::read_dir(path) {
        Ok(entries) => entries,
        Err(_) => return 0,
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };

        // Links are skipped so a loop or a target outside the folder is never counted.
        if file_type.is_symlink() {
            continue;
        }

        if file_type.is_dir() {
            total = total.saturating_add(dir_size(entry.path().as_path()));
            continue;
        }

        if file_type.is_file()
            && let Ok(metadata) = entry.metadata()
        {
            total = total.saturating_add(metadata.len());
        }
    }

    total
}

#[tauri::command]
pub fn data_dir_size(app: tauri::AppHandle) -> Result<u64, String> {
    use tauri::Manager;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(dir_size(&dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_text_strips_bom_and_normalizes_crlf() {
        let bytes = b"\xEF\xBB\xBFhello\r\nworld";
        assert_eq!(decode_text(bytes).unwrap(), "hello\nworld");
    }

    #[test]
    fn decode_text_rejects_invalid_utf8() {
        let bytes = [0xff, 0xfe, 0x00];
        assert_eq!(decode_text(&bytes).unwrap_err(), "File is not UTF-8 text");
    }

    #[test]
    fn decode_text_rejects_oversize() {
        let bytes = vec![0u8; MAX_TEXT_BYTES + 1];
        assert_eq!(decode_text(&bytes).unwrap_err(), "File is larger than 5 MB");
    }

    #[test]
    fn is_markdown_ext_matches_md_and_markdown_case_insensitive() {
        assert!(is_markdown_ext(Path::new("a.md")));
        assert!(is_markdown_ext(Path::new("a.MD")));
        assert!(is_markdown_ext(Path::new("a.markdown")));
        assert!(is_markdown_ext(Path::new("a.Markdown")));
        assert!(!is_markdown_ext(Path::new("a.txt")));
        assert!(!is_markdown_ext(Path::new("a")));
    }

    #[test]
    fn sanitize_strips_forbidden_chars_and_traversal() {
        assert_eq!(sanitize_file_name("../..\\evil"), "evil");
        assert_eq!(sanitize_file_name("a/b\\c"), "abc");
        assert_eq!(sanitize_file_name("<a>"), "a");
    }

    #[test]
    fn sanitize_empty_or_only_dots() {
        assert_eq!(sanitize_file_name(""), "note");
        assert_eq!(sanitize_file_name("..."), "note");
        assert_eq!(sanitize_file_name(" . . "), "note");
    }

    #[test]
    fn sanitize_length_cap() {
        let long = "a".repeat(100);
        assert_eq!(sanitize_file_name(&long).len(), 80);
    }

    #[test]
    fn sanitize_reserved_names() {
        assert_eq!(sanitize_file_name("CON"), "_CON");
        assert_eq!(sanitize_file_name("con.txt"), "_con.txt");
        assert_eq!(sanitize_file_name("COM1"), "_COM1");
        assert_eq!(sanitize_file_name("LPT9"), "_LPT9");
        assert_eq!(sanitize_file_name("computer"), "computer");
    }

    #[test]
    fn dir_size_sums_nested_files() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("files_test_{}_{}", std::process::id(), now));
        let sub = root.join("sub");

        std::fs::create_dir_all(&sub).expect("create test directories");
        std::fs::write(root.join("top.bin"), [0u8; 3]).expect("write top-level file");
        std::fs::write(sub.join("nested.bin"), [0u8; 5]).expect("write nested file");

        assert_eq!(dir_size(&root), 8);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn dir_size_of_missing_path_is_zero() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let missing =
            std::env::temp_dir().join(format!("files_missing_{}_{}", std::process::id(), now));

        assert_eq!(dir_size(&missing), 0);
    }
}
