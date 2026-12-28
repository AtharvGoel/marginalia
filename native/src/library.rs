use crate::epub;
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde_json::{json, Value as V};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn text<'a>(v: &'a V, k: &str) -> Result<&'a str> {
    v[k].as_str().context("Missing text field")
}
fn location(s: &str) -> Result<()> {
    ensure!(
        s.len() <= 8192
            && s.starts_with("epubcfi(/")
            && s.ends_with(')')
            && !s.chars().any(char::is_control),
        "Invalid EPUB location"
    );
    Ok(())
}
fn verify(db: &Connection) -> Result<()> {
    ensure!(
        db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? == "ok",
        "Library integrity check failed. Keep the original and restore a backup."
    );
    ensure!(
        !db.prepare("PRAGMA foreign_key_check")?.exists([])?,
        "Library contains orphaned records."
    );
    Ok(())
}
pub struct Library {
    db: Connection,
    root: PathBuf,
}
impl Library {
    pub fn open(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(root.join("books"))?;
        let path = root.join("lab.sqlite");
        let existing = path.exists();
        let db = Connection::open(&path)?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        ensure!(
            version <= 1,
            "This library needs a newer Marginalia version."
        );
        verify(&db)?;
        if existing && version < 1 {
            let backups = root.join("backups");
            fs::create_dir_all(&backups)?;
            let file = backups.join(format!("schema-{version}-{}.sqlite", uuid::Uuid::new_v4()));
            db.execute("VACUUM INTO ?1", [file.to_string_lossy().as_ref()])?;
            verify(&Connection::open_with_flags(
                file,
                OpenFlags::SQLITE_OPEN_READ_ONLY,
            )?)?;
        }
        db.execute_batch("PRAGMA foreign_keys=ON; BEGIN IMMEDIATE;
 CREATE TABLE IF NOT EXISTS books(id TEXT PRIMARY KEY,entry TEXT NOT NULL,cover TEXT);
 CREATE TABLE IF NOT EXISTS notes(id TEXT PRIMARY KEY,book TEXT REFERENCES books(id) ON DELETE CASCADE,cfi TEXT,record TEXT NOT NULL,UNIQUE(book,cfi));
 CREATE TABLE IF NOT EXISTS settings(id INTEGER PRIMARY KEY,prefs TEXT NOT NULL); PRAGMA user_version=1; COMMIT;")?;
        Ok(Self { db, root })
    }
    fn rows(&self, query: &str, id: &str) -> Result<V> {
        let mut stmt = self.db.prepare(query)?;
        let mut rows = stmt.query([id])?;
        let mut all = vec![];
        while let Some(row) = rows.next()? {
            all.push(serde_json::from_str::<V>(&row.get::<_, String>(0)?)?)
        }
        Ok(V::Array(all))
    }
    fn entry(&self, id: &str) -> Result<V> {
        Ok(serde_json::from_str(
            &self
                .db
                .query_row("SELECT entry FROM books WHERE id=?", [id], |r| {
                    r.get::<_, String>(0)
                })
                .context("Book not found")?,
        )?)
    }
    pub fn read(&self, id: &str) -> Result<Vec<u8>> {
        self.entry(id)?;
        let data=epub::content(&epub::path(&self.root,id)?).map_err(|_|anyhow::anyhow!("Book copy unavailable. Add the original EPUB again to repair it without losing notes."))?;
        use sha2::{Digest, Sha256};
        ensure!(
            format!("{:x}", Sha256::digest(&data)) == id,
            "Damaged book copy. Add the original EPUB again to restore it."
        );
        Ok(data)
    }
    pub fn import(&self, file: &Path) -> Result<()> {
        let b = epub::parse(file)?;
        epub::store(&self.root, &b)?;
        let entry =
            json!({"id":b.id,"title":b.title,"author":b.author,"added":now(),"bookmarks":[]});
        self.db.execute(
            "INSERT OR IGNORE INTO books VALUES(?,?,?)",
            params![b.id, entry.to_string(), b.cover],
        )?;
        Ok(())
    }
    pub fn run(&mut self, op: &str, id: &str, v: V) -> Result<V> {
        match op {
            "list" => self.rows(
                "SELECT entry FROM books WHERE ?1 IS NOT NULL ORDER BY rowid",
                id,
            ),
            "inspect" => Ok(
                json!({"entry":self.entry(id)?,"cover":self.db.query_row("SELECT cover FROM books WHERE id=?",[id],|r|r.get::<_,Option<String>>(0))?}),
            ),
            "update" => {
                let mut entry = self.entry(id)?;
                if let Some(s) = v["location"].as_str() {
                    location(s)?;
                    entry["location"] = json!(s)
                }
                if let Some(marks) = v["bookmarks"].as_array() {
                    for mark in marks {
                        location(mark.as_str().context("Invalid bookmark")?)?;
                    }
                    entry["bookmarks"] = json!(marks)
                }
                for k in ["title", "author"] {
                    if let Some(s) = v[k].as_str() {
                        entry[k] = json!(s)
                    }
                }
                entry["lastOpened"] = json!(now());
                self.db.execute(
                    "UPDATE books SET entry=? WHERE id=?",
                    params![entry.to_string(), id],
                )?;
                Ok(entry)
            }
            "remove" => {
                let p = epub::path(&self.root, id)?;
                self.entry(id)?;
                let tx = self.db.transaction()?;
                tx.execute("DELETE FROM books WHERE id=?", [id])?;
                if p.try_exists()? {
                    fs::remove_file(p)?
                }
                tx.commit()?;
                self.run("list", "", V::Null)
            }
            "notes" => self.rows("SELECT record FROM notes WHERE book=? ORDER BY rowid", id),
            "save" => {
                let cfi = text(&v, "cfi")?;
                location(cfi)?;
                ensure!(cfi.matches(',').count() >= 2, "Select a passage");
                let note = text(&v, "note")?.trim();
                let quote = text(&v, "text")?;
                ensure!(
                    !quote.trim().is_empty()
                        && quote.chars().count() <= 20000
                        && note.chars().count() <= 50000,
                    "Invalid note or passage length"
                );
                ensure!(
                    matches!(
                        v["color"].as_str(),
                        Some("yellow" | "green" | "blue" | "pink")
                    ) || (v["color"].is_null() && !note.is_empty()),
                    "Choose a colour or enter a note"
                );
                let t = now();
                let key = uuid::Uuid::new_v4().to_string();
                let record = json!({"id":key,"bookId":id,"createdAt":t,"updatedAt":t,"cfi":cfi,"note":note,"color":v["color"],"text":quote});
                self.db.execute("INSERT INTO notes VALUES(?,?,?,?) ON CONFLICT(book,cfi) DO UPDATE SET record=json_set(excluded.record,'$.id',notes.id,'$.createdAt',json_extract(notes.record,'$.createdAt'))",params![key,id,cfi,record.to_string()])?;
                self.run("notes", id, V::Null)
            }
            "delete" => {
                self.db.execute(
                    "DELETE FROM notes WHERE book=? AND id=?",
                    params![id, v.as_str()],
                )?;
                self.run("notes", id, V::Null)
            }
            "get" => Ok(serde_json::from_str(
                &self
                    .db
                    .query_row("SELECT prefs FROM settings WHERE id=1", [], |r| {
                        r.get::<_, String>(0)
                    })
                    .optional()?
                    .unwrap_or("null".into()),
            )?),
            "prefs" | "migrate" => {
                if op == "migrate" {
                    let old = self.run("get", "", V::Null)?;
                    if !old.is_null() {
                        return Ok(old);
                    }
                }
                for (k, lo, hi) in [
                    ("fontSize", 14., 30.),
                    ("margin", 8., 64.),
                    ("lineHeight", 1.3, 2.2),
                    ("sidebarWidth", 220., 420.),
                    ("readingWidth", 480., 1200.),
                ] {
                    ensure!(
                        v[k].as_f64().is_some_and(|n| (lo..=hi).contains(&n)),
                        "Invalid reading setting {k}"
                    )
                }
                ensure!(
                    matches!(text(&v, "theme")?, "light" | "sepia" | "dark")
                        && matches!(text(&v, "layout")?, "scroll" | "paginated")
                        && matches!(
                            text(&v, "fontFamily")?,
                            "book" | "serif" | "sans" | "mono" | "Lora" | "Literata"
                        )
                        && v["sidebarCollapsed"].is_boolean(),
                    "Invalid preferences"
                );
                self.db.execute(
                    "INSERT OR REPLACE INTO settings VALUES(1,?)",
                    [v.to_string()],
                )?;
                Ok(v)
            }
            _ => anyhow::bail!("Unknown operation"),
        }
    }
    // One-way migration. Build beside the destination, publish only after all copies succeed.
    pub fn copy_from(source: &Path, destination: &Path) -> Result<()> {
        Self::copy_progress(source, destination, |_, _| {})
    }
    pub fn copy_progress(
        source: &Path,
        destination: &Path,
        progress: impl Fn(usize, usize),
    ) -> Result<()> {
        ensure!(
            !destination.exists(),
            "The experimental library already exists"
        );
        let db = Connection::open_with_flags(
            source.join("library.sqlite"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        db.execute_batch("BEGIN")?;
        let version = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?;
        ensure!(
            (1..=3).contains(&version),
            "Unsupported Electron library version"
        );
        verify(&db)?;
        let ids = db
            .prepare("SELECT id FROM books")?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut needed = 64 * 1024 * 1024 + source.join("library.sqlite").metadata()?.len() * 2;
        for id in &ids {
            needed += epub::path(source, id)?
                .metadata()
                .context("A book copy is missing. Repair it in Electron and retry.")?
                .len()
                + 512 * 1024;
        }
        ensure!(
            fs2::available_space(destination.parent().context("Missing destination folder")?)?
                >= needed,
            "Free at least {} MiB before retrying.",
            needed / 1048576 + 1
        );
        progress(0, ids.len());
        let stage = destination.with_extension(uuid::Uuid::new_v4().to_string());
        let result = (|| -> Result<()> {
            let mut lab = Self::open(stage.clone())?;
            let mut books = db.prepare(
                "SELECT id,title,author,added,lastOpened,location FROM books ORDER BY added,id",
            )?;
            let mut rows = books.query([])?;
            let mut completed = 0;
            while let Some(r) = rows.next()? {
                let id: String = r.get(0)?;
                let file = epub::path(source, &id)?;
                let b = epub::parse(&file).with_context(|| {
                    format!(
                        "Could not import book {}. Check it in Electron.",
                        completed + 1
                    )
                })?;
                ensure!(b.id == id, "Book hash mismatch");
                epub::store(&stage, &b)?;
                ensure!(
                    lab.root
                        .join("books")
                        .join(format!("{id}.epub"))
                        .metadata()?
                        .len()
                        == b.bytes.len() as u64,
                    "Incomplete copy"
                );
                completed += 1;
                progress(completed, ids.len());
                let marks = db
                    .prepare("SELECT cfi FROM bookmarks WHERE book_id=? ORDER BY ordinal")?
                    .query_map([&id], |m| m.get::<_, String>(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                let entry = json!({"id":id,"title":r.get::<_,String>(1)?,"author":r.get::<_,String>(2)?,"added":r.get::<_,i64>(3)?,"lastOpened":r.get::<_,Option<i64>>(4)?,"location":r.get::<_,Option<String>>(5)?,"bookmarks":marks});
                lab.db.execute(
                    "INSERT INTO books VALUES(?,?,?)",
                    params![id, entry.to_string(), b.cover],
                )?;
            }
            if version == 3 {
                let mut notes=db.prepare("SELECT id,book_id,cfi,json_object('id',id,'bookId',book_id,'cfi',cfi,'text',text,'color',color,'note',note,'createdAt',created_at,'updatedAt',updated_at) FROM annotations ORDER BY created_at")?;
                let mut rows = notes.query([])?;
                while let Some(r) = rows.next()? {
                    lab.db.execute(
                        "INSERT INTO notes VALUES(?,?,?,?)",
                        params![
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, String>(2)?,
                            r.get::<_, String>(3)?
                        ],
                    )?;
                }
            }
            if version==1 {
 if let Some((theme,size))=db.query_row("SELECT theme,font_size FROM preferences WHERE id=1",[],|r| Ok((r.get::<_,String>(0)?,r.get::<_,f64>(1)?))).optional()?{
 let mut prefs:V=serde_json::from_str(include_str!("../../shared/reading-defaults.json"))?;
 prefs["theme"]=json!(theme);prefs["fontSize"]=json!(size);
 lab.run("prefs","",prefs)?;
 }
} else if let Some(s)=db.query_row("SELECT json_object('theme',theme,'fontSize',font_size,'fontFamily',font_family,'lineHeight',line_height,'margin',margin,'readingWidth',reading_width,'layout',layout,'sidebarWidth',sidebar_width,'sidebarCollapsed',json(iif(sidebar_collapsed,'true','false'))) FROM preferences WHERE id=1",[],|r|r.get::<_,String>(0)).optional()?{
 lab.run("prefs","",serde_json::from_str(&s)?)?;}
            verify(&lab.db)?;
            ensure!(completed == ids.len(), "Incomplete book transfer");
            ensure!(
                version < 3
                    || db.query_row("SELECT count(*) FROM annotations", [], |r| r
                        .get::<_, i64>(0))?
                        == lab
                            .db
                            .query_row("SELECT count(*) FROM notes", [], |r| r.get::<_, i64>(0))?,
                "Incomplete notes transfer"
            );
            drop(lab);
            fs::rename(&stage, destination)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(stage);
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_restore_remove() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("lab");
        let source = Path::new("../test-results/sample.epub");
        let mut lab = Library::open(root.clone())?;
        lab.import(source)?;
        lab.import(source)?;
        let books = lab.run("list", "", V::Null)?;
        assert_eq!(books.as_array().unwrap().len(), 1);
        assert_eq!(books[0]["title"], "A Quiet Beginning");
        let id = books[0]["id"].as_str().unwrap();
        let pos = "epubcfi(/6/2!/4/2/1:2)";
        let v = json!({"location":pos,"bookmarks":[pos]});
        lab.run("update", id, v)?;
        let note = json!({"text":"word","cfi":"epubcfi(/6/2!/4/2,/1:0,/1:4)","color":"blue","note":"note"});
        let saved = lab.run("save", id, note.clone())?;
        lab.run("save", id, note)?;
        drop(lab);
        let mut lab = Library::open(root)?;
        assert_eq!(lab.entry(id)?["bookmarks"][0], pos);
        assert_eq!(lab.entry(id)?["location"], pos);
        let notes = lab.run("notes", id, V::Null)?;
        assert_eq!(notes[0]["id"], saved[0]["id"]);
        assert_eq!(notes.as_array().unwrap().len(), 1);
        lab.run("remove", id, V::Null)?;
        assert!(source.exists());
        assert_eq!(lab.run("notes", id, V::Null)?, json!([]));
        Ok(())
    }
    #[test]
    fn safeguards() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().to_path_buf();
        let mut lab = Library::open(root.clone())?;
        let file = Path::new("../test-results/sample.epub");
        lab.import(file)?;
        let books = lab.run("list", "", V::Null)?;
        let id = books[0]["id"].as_str().unwrap();
        let copy = epub::path(&root, id)?;
        fs::write(&copy, b"bad")?;
        assert!(lab.read(id).is_err());
        lab.import(file)?;
        assert!(lab.read(id).is_ok());
        fs::remove_file(&copy)?;
        assert!(lab.read(id).is_err());
        lab.import(file)?;
        lab.db.execute_batch("PRAGMA user_version=0")?;
        drop(lab);
        let lab = Library::open(root.clone())?;
        assert_eq!(fs::read_dir(root.join("backups"))?.count(), 1);
        lab.db.execute_batch("PRAGMA user_version=99")?;
        drop(lab);
        assert!(Library::open(root).is_err());
        Ok(())
    }
    #[test]
    fn large_shelf() -> Result<()> {
        let d = tempfile::tempdir()?;
        let mut lab = Library::open(d.path().into())?;
        let tx = lab.db.transaction()?;
        for n in 0..1000 {
            let id = format!("{n:064x}");
            tx.execute(
                "INSERT INTO books VALUES(?,?,NULL)",
                params![
                    id,
                    json!({"id":id,"title":format!("Example {n}"),"added":n,"bookmarks":[]})
                        .to_string()
                ],
            )?;
        }
        tx.commit()?;
        let all = lab.run("list", "", V::Null)?;
        assert_eq!(all.as_array().unwrap().len(), 1000);
        let id = all[999]["id"].as_str().unwrap();
        assert_eq!(
            lab.run("inspect", id, V::Null)?["entry"]["title"],
            "Example 999"
        );
        Ok(())
    }
    #[test]
    fn electron_copy() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("copy");
        let base = Path::new("../test-results");
        let source = base.join(fs::read_to_string(base.join("source-name"))?);
        let source = source.as_path();
        Library::copy_from(source, &root)?;
        assert!(Library::copy_from(source, &root).is_err());
        let mut lab = Library::open(root)?;
        let row = lab.run("list", "", V::Null)?;
        let id = row[0]["id"].as_str().unwrap();
        assert_eq!(lab.run("get", "", V::Null)?["theme"], "dark");
        assert_eq!(row[0]["bookmarks"][0], row[0]["location"]);
        assert!(row[0]["location"].is_string());
        assert_eq!(lab.run("notes", id, V::Null)?[0]["note"], "Migrated");
        assert_eq!(lab.read(id)?, fs::read("../test-results/sample.epub")?);
        Ok(())
    }
}
