use crate::note::Note;
use std::fs;
use std::io::{self, Write};
use serde_json;

const FILE_PATH: &str = "notes.json";

pub fn save_notes(notes: &Vec<Note>) -> io::Result<()> {
    let json = serde_json::to_string_pretty(&notes).unwrap();
    fs::write(FILE_PATH, json)?;
    Ok(())
}

pub fn load_notes() -> io::Result<Vec<Note>> {
    let data = fs::read_to_string(FILE_PATH).unwrap_or("[]".to_string());
    let notes: Vec<Note> = serde_json::from_str(&data).unwrap_or(vec![]);
    Ok(notes)
}