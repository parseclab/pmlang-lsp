// documents.rs
use dashmap::DashMap;

/// Хранилище открытых документов
pub struct DocumentStore {
    docs: DashMap<String, String>,
}

impl DocumentStore {
    pub fn new() -> Self {
        Self {
            docs: DashMap::new(),
        }
    }

    pub fn insert(&self, uri: String, text: String) {
        self.docs.insert(uri, text);
    }

    pub fn get(&self, uri: &str) -> Option<String> {
        self.docs.get(uri).map(|v| v.clone())
    }

    pub fn remove(&self, uri: &str) {
        self.docs.remove(uri);
    }
}

impl Default for DocumentStore {
    fn default() -> Self {
        Self::new()
    }
}
