use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TokenKind {
    Word,
    Punct,
    Space,
    Newline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dialogue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub style: String,
    pub name: String,
    pub text_raw: String,
    pub text_lines: Vec<Vec<Token>>, // tokenized per line
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subtitle {
    pub dialogues: Vec<Dialogue>,
    pub duration_ms: u32,
    pub start_index: Vec<u32>, // start_ms index for binary search
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Favorite {
    pub word: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FavoritesStore {
    pub items: std::collections::HashMap<String, Favorite>,
}

impl FavoritesStore {
    pub fn add(&mut self, word: &str) {
        let key = word.to_ascii_lowercase();
        let entry = self.items.entry(key.clone()).or_insert(Favorite {
            word: key.clone(),
            count: 0,
        });
        entry.count += 1;
    }
}
