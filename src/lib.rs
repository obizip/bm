use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("bookmark '{0}' already exists")]
    DuplicateName(String),

    #[error("bookmark '{0}' not found")]
    NotFound(String),

    #[error(transparent)]
    Io(#[from] io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

type BookmarkMap = HashMap<String, String>;

pub struct BookmarkManager {
    bookmarks: BookmarkMap,
    path: PathBuf,
}

impl BookmarkManager {
    pub fn load() -> Self {
        let path = data_file_path();
        Self::load_from(path)
    }

    pub fn load_from(path: PathBuf) -> Self {
        let bookmarks = match fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => HashMap::new(),
        };
        BookmarkManager { bookmarks, path }
    }

    pub fn add(&mut self, name: &str) -> Result<()> {
        if self.bookmarks.contains_key(name) {
            return Err(Error::DuplicateName(name.to_string()));
        }
        let cwd = std::env::current_dir()?;
        self.bookmarks
            .insert(name.to_string(), cwd.to_string_lossy().to_string());
        Ok(())
    }

    pub fn delete(&mut self, name: &str) -> Result<()> {
        if self.bookmarks.remove(name).is_none() {
            return Err(Error::NotFound(name.to_string()));
        }
        Ok(())
    }

    pub fn list(&self) -> Vec<(&str, &str)> {
        let mut pairs: Vec<_> = self
            .bookmarks
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        pairs.sort_by(|a, b| a.0.cmp(b.0));
        pairs
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.bookmarks)?;
        fs::write(&self.path, json)?;
        Ok(())
    }
}

fn data_file_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("bm").join("bm.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn empty_manager(path: PathBuf) -> BookmarkManager {
        BookmarkManager {
            bookmarks: HashMap::new(),
            path,
        }
    }

    #[test]
    fn test_empty_list() {
        let dir = TempDir::new().unwrap();
        let manager = empty_manager(dir.path().join("bm.json"));
        assert!(manager.list().is_empty());
    }

    #[test]
    fn test_add_and_list() {
        let dir = TempDir::new().unwrap();
        let mut manager = empty_manager(dir.path().join("bm.json"));

        manager.add("foo").unwrap();
        manager.add("bar").unwrap();

        let list = manager.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].0, "bar");
        assert_eq!(list[1].0, "foo");
    }

    #[test]
    fn test_add_duplicate() {
        let dir = TempDir::new().unwrap();
        let mut manager = empty_manager(dir.path().join("bm.json"));

        manager.add("foo").unwrap();
        let err = manager.add("foo").unwrap_err();
        assert!(matches!(err, Error::DuplicateName(_)));
    }

    #[test]
    fn test_delete_existing() {
        let dir = TempDir::new().unwrap();
        let mut manager = empty_manager(dir.path().join("bm.json"));

        manager.add("foo").unwrap();
        manager.delete("foo").unwrap();
        assert!(manager.list().is_empty());
    }

    #[test]
    fn test_delete_nonexistent() {
        let dir = TempDir::new().unwrap();
        let mut manager = empty_manager(dir.path().join("bm.json"));

        let err = manager.delete("foo").unwrap_err();
        assert!(matches!(err, Error::NotFound(_)));
    }

    #[test]
    fn test_save_and_load() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("bm.json");

        let data = r#"{"alpha":"/a","beta":"/b"}"#;
        fs::write(&path, data).unwrap();

        let manager = BookmarkManager::load_from(path.clone());
        let list = manager.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].0, "alpha");
        assert_eq!(list[0].1, "/a");
        assert_eq!(list[1].0, "beta");
        assert_eq!(list[1].1, "/b");
    }

    #[test]
    fn test_roundtrip() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("bm.json");

        {
            let mut manager = empty_manager(path.clone());
            manager.add("proj_a").unwrap();
            manager.add("proj_b").unwrap();
            manager.save().unwrap();
        }

        let loaded = BookmarkManager::load_from(path);
        let list = loaded.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].0, "proj_a");
        assert_eq!(list[1].0, "proj_b");
    }

    #[test]
    fn test_load_nonexistent_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("nonexistent.json");
        let manager = BookmarkManager::load_from(path);
        assert!(manager.list().is_empty());
    }
}
