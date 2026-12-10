//! Reading files for the Markdown reader: the text itself (capped, so a huge
//! log named .md can't stall the window) and pictures it refers to, handed
//! back as data URIs the webview can show without a file-protocol scope.

use serde::Serialize;
use std::io::Read;

/// Largest text the reader will take in one go.
const TEXT_CAP: u64 = 4 * 1024 * 1024;
/// Largest picture inlined into a document.
const IMAGE_CAP: u64 = 24 * 1024 * 1024;

#[derive(Serialize)]
pub struct TextFile {
    text: String,
    /// The file was longer than the cap and has been cut short.
    truncated: bool,
    /// Modified time, seconds since the epoch (0 if unknown).
    modified: u64,
}

fn read_capped(path: &str, cap: u64) -> Result<(Vec<u8>, bool, u64), String> {
    let f = std::fs::File::open(path).map_err(|e| format!("Can't open {path}: {e}"))?;
    let meta = f.metadata().map_err(|e| format!("Can't read {path}: {e}"))?;
    if meta.is_dir() {
        return Err(format!("{path} is a folder"));
    }
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    let mut buf = Vec::with_capacity(meta.len().min(cap) as usize);
    f.take(cap).read_to_end(&mut buf).map_err(|e| format!("Can't read {path}: {e}"))?;
    Ok((buf, meta.len() > cap, modified))
}

/// The text of a file (UTF-8, invalid bytes replaced), at most 4 MB.
#[tauri::command]
pub async fn read_text(path: String) -> Result<TextFile, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (mut bytes, truncated, modified) = read_capped(&path, TEXT_CAP)?;
        // Don't leave half a character at the cut.
        if truncated {
            while !bytes.is_empty() && std::str::from_utf8(&bytes).is_err() && bytes.len() > TEXT_CAP as usize - 4 {
                bytes.pop();
            }
        }
        let text = match String::from_utf8(bytes) {
            Ok(s) => s,
            Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
        };
        Ok(TextFile { text, truncated, modified })
    })
    .await
    .map_err(|e| e.to_string())?
}

fn image_mime(path: &str) -> Option<&'static str> {
    let ext = path.rsplit('.').next()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "avif" => "image/avif",
        "heic" => "image/heic",
        "tif" | "tiff" => "image/tiff",
        _ => return None,
    })
}

/// A picture as a data URI (for images a document links to by path).
#[tauri::command]
pub async fn image_data_uri(path: String) -> Result<String, String> {
    use base64::Engine as _;
    let mime = image_mime(&path).ok_or_else(|| format!("{path} isn't a picture"))?;
    tauri::async_runtime::spawn_blocking(move || {
        let (bytes, truncated, _) = read_capped(&path, IMAGE_CAP)?;
        if truncated {
            return Err(format!("{path} is too big to show inline"));
        }
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Ok(format!("data:{mime};base64,{b64}"))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_by_extension() {
        assert_eq!(image_mime("/a/b.PNG"), Some("image/png"));
        assert_eq!(image_mime("/a/b.svg"), Some("image/svg+xml"));
        assert_eq!(image_mime("/a/b.md"), None);
    }

    #[test]
    fn caps_long_files() {
        let dir = std::env::temp_dir().join(format!("fathom-textfile-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("x.md");
        std::fs::write(&p, "hello").unwrap();
        let (b, cut, _) = read_capped(p.to_str().unwrap(), 3).unwrap();
        assert_eq!((b.as_slice(), cut), (&b"hel"[..], true));
        let (b, cut, _) = read_capped(p.to_str().unwrap(), 10).unwrap();
        assert_eq!((b.as_slice(), cut), (&b"hello"[..], false));
        std::fs::remove_dir_all(&dir).ok();
    }
}
