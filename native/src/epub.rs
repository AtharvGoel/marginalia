use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
};
use zip::ZipArchive;
type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;
const MB: u64 = 1024 * 1024;
pub struct Book {
    pub id: String,
    pub title: String,
    pub author: String,
    pub cover: Option<String>,
    pub bytes: Vec<u8>,
}
pub fn path(root: &Path, id: &str) -> Result<PathBuf> {
    ensure!(
        id.len() == 64
            && id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "Invalid book identifier"
    );
    Ok(root.join("books").join(format!("{id}.epub")))
}
pub fn content(file: &Path) -> Result<Vec<u8>> {
    let f = fs::File::open(file).context("Cannot open this EPUB file")?;
    ensure!(f.metadata()?.len() <= 100 * MB, "Book exceeds 100 MiB");
    let mut data = Vec::new();
    f.take(100 * MB + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= 100 * MB, "Book exceeds 100 MiB");
    Ok(data)
}
fn part(a: &mut Archive, name: &str, max: u64) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    a.by_name(name)?.take(max + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= max, "Oversized EPUB component");
    Ok(data)
}
fn thumbnail(data: Vec<u8>) -> Result<String> {
    let mut reader = image::ImageReader::new(Cursor::new(data)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(12000);
    limits.max_image_height = Some(12000);
    limits.max_alloc = Some(128 * MB);
    reader.limits(limits);
    let mut out = Cursor::new(Vec::new());
    reader
        .decode()?
        .thumbnail(256, 384)
        .write_to(&mut out, image::ImageFormat::Png)?;
    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(out.into_inner())
    ))
}
fn xml(a: &mut Archive, name: &str) -> Result<String> {
    Ok(String::from_utf8_lossy(&part(a, name, 4 * MB)?).into_owned())
}
pub fn parse(file: &Path) -> Result<Book> {
    let bytes = content(file)?;
    let mut a = ZipArchive::new(Cursor::new(bytes.as_slice())).context("Invalid EPUB archive")?;
    ensure!(a.len() <= 20000, "Too many EPUB entries");
    let mut total = 0u64;
    for i in 0..a.len() {
        let f = a.by_index(i)?;
        ensure!(
            f.enclosed_name().is_some()
                && !f.name().split(['/', '\\']).any(|p| p == "..")
                && !f.name().contains(':'),
            "Unsafe EPUB path"
        );
        total = total.saturating_add(f.size());
        ensure!(total <= 300 * MB, "Expanded EPUB exceeds 300 MiB");
    }
    ensure!(
        part(&mut a, "mimetype", 64)? == b"application/epub+zip",
        "Invalid EPUB mimetype"
    );
    let container = xml(&mut a, "META-INF/container.xml")?;
    let doc = roxmltree::Document::parse(&container)?;
    ensure!(
        doc.root_element().has_tag_name("container"),
        "Invalid container"
    );
    let opf = doc
        .descendants()
        .find(|n| {
            n.has_tag_name("rootfile")
                && n.attribute("media-type") == Some("application/oebps-package+xml")
        })
        .and_then(|n| n.attribute("full-path"))
        .context("Missing EPUB package")?;
    let package = xml(&mut a, opf)?;
    let doc = roxmltree::Document::parse(&package).context("Invalid EPUB package XML")?;
    ensure!(
        doc.root_element().has_tag_name("package"),
        "Invalid EPUB package"
    );
    let manifest: std::collections::HashMap<_, _> = doc
        .descendants()
        .filter(|n| n.has_tag_name("item"))
        .filter_map(|n| Some((n.attribute("id")?, n.attribute("href")?)))
        .collect();
    let base = url::Url::parse("https://epub.invalid/")?.join(opf)?;
    let mut count = 0;
    for n in doc.descendants().filter(|n| n.has_tag_name("itemref")) {
        let href = manifest
            .get(n.attribute("idref").unwrap_or(""))
            .context("Missing EPUB manifest item")?;
        ensure!(
            !href.starts_with('/') && !href.contains(':') && !href.contains('\\'),
            "Invalid chapter path"
        );
        let url = base.join(href)?;
        let key = percent_encoding::percent_decode_str(url.path().trim_start_matches('/'))
            .decode_utf8()?;
        ensure!(a.index_for_name(&key).is_some(), "Missing EPUB chapter");
        count += 1;
    }
    ensure!(count > 0, "Missing EPUB reading order");
    let field = |name: &str| {
        doc.descendants()
            .find(|n| n.has_tag_name(name))
            .and_then(|n| n.text())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let title = field("title").unwrap_or_else(|| {
        file.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    });
    let mut authors = Vec::new();
    let roles: std::collections::HashMap<_, _> = doc
        .descendants()
        .filter(|n| n.has_tag_name("meta") && n.attribute("property") == Some("role"))
        .filter_map(|n| Some((n.attribute("refines")?.strip_prefix('#')?, n.text()?.trim())))
        .collect();
    for n in doc.descendants().filter(|n| n.has_tag_name("creator")) {
        let role = n
            .attribute(("http://www.idpf.org/2007/opf", "role"))
            .or_else(|| n.attribute("id").and_then(|k| roles.get(k).copied()));
        let s = n.text().unwrap_or("").trim();
        if matches!(role, None | Some("aut")) && !s.is_empty() && !authors.contains(&s) {
            authors.push(s)
        }
    }
    let author = if authors.is_empty() {
        "Unknown author".into()
    } else {
        authors.join("; ")
    };
    let cover_id = doc
        .descendants()
        .find(|n| n.has_tag_name("meta") && n.attribute("name") == Some("cover"))
        .and_then(|n| n.attribute("content"));
    let cover = doc
        .descendants()
        .filter(|n| n.has_tag_name("item"))
        .find(|n| {
            n.attribute("properties")
                .unwrap_or("")
                .split_whitespace()
                .any(|v| v == "cover-image")
                || cover_id.is_some() && n.attribute("id") == cover_id
        })
        .and_then(|n| n.attribute("href"))
        .and_then(|href| resolve_cover(&mut a, &base, href, 0))
        .or_else(|| {
            doc.descendants()
                .find(|n| n.has_tag_name("reference") && n.attribute("type") == Some("cover"))
                .and_then(|n| n.attribute("href"))
                .and_then(|href| resolve_cover(&mut a, &base, href, 0))
        });
    Ok(Book {
        id: format!("{:x}", Sha256::digest(&bytes)),
        title,
        author,
        cover,
        bytes,
    })
}
pub fn store(root: &Path, b: &Book) -> Result<()> {
    let target = path(root, &b.id)?;
    if target.exists() && content(&target).is_ok_and(|data| data == b.bytes) {
        return Ok(());
    }
    let temp = target.with_extension(uuid::Uuid::new_v4().to_string());
    let result = (|| -> Result<()> {
        let mut f = fs::File::create_new(&temp)?;
        f.write_all(&b.bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&temp, target)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_bad_inputs() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("bad.epub");
        fs::write(&f, b"bad").unwrap();
        assert!(parse(&f).is_err());
        assert!(path(d.path(), "../x").is_err());
    }
}

fn resolve_cover(a: &mut Archive, base: &url::Url, href: &str, depth: u8) -> Option<String> {
    if depth > 2 || href.contains(':') || href.starts_with('/') || href.contains('\\') {
        return None;
    }
    let url = base.join(href).ok()?;
    let name = percent_encoding::percent_decode_str(url.path().trim_start_matches('/'))
        .decode_utf8()
        .ok()?;
    let bytes = part(a, &name, 8 * MB).ok()?;
    if image::guess_format(&bytes).is_ok() {
        return thumbnail(bytes).ok();
    }
    let xml = String::from_utf8_lossy(&bytes);
    let doc = roxmltree::Document::parse(&xml).ok()?;
    let result = doc
        .descendants()
        .filter(|n| n.has_tag_name("image") || n.has_tag_name("img"))
        .take(4)
        .find_map(|n| {
            let src = n
                .attributes()
                .find(|attr| matches!(attr.name(), "src" | "href"))?;
            resolve_cover(a, &url, src.value(), depth + 1)
        });
    result
}
#[cfg(test)]
#[test]
fn cover_formats() {
    for style in ["epub2", "epub3", "wrapper"] {
        let b = parse(Path::new(&format!("../test-results/{style}.epub"))).unwrap();
        assert!(b.cover.unwrap().starts_with("data:image/png;base64,"));
        assert_eq!(b.author, "Test, Reader");
    }
}
