use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Note {
    pub title: String,
    pub content: String,
    pub tab: String,
}

impl Note {
    pub fn new(title: &str, content: &str, tab: &str) -> Note {
        Note {
            title: title.to_string(),
            content: content.to_string(),
            tab: tab.to_string(),
        }
    }
}
