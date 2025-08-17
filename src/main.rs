mod note;
mod storage;

use clap::{Parser, Subcommand};
use note::Note;
use storage::{save_notes, load_notes};

#[derive(Parser)]
#[command(name = "TabNotepad")]
#[command(about = "Terminal tab-based notepad", long_about = None)]
struct Cli {
    #[command(subcommand)] 
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        title: String,
        content: String,
        tab: String,
    },
    List {
        tab: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();
    let mut notes = load_notes().unwrap_or_default(); 

    match &cli.command {
        Commands::Add { title, content, tab } => {
            let note = Note::new(title, content, tab);
            notes.push(note);
            save_notes(&notes).unwrap();
            println!("Note added");
        }
        Commands::List { tab } => {
            for note in notes.iter() {
                if tab.is_none() || tab.as_ref().unwrap() == &note.tab {
                    println!("[{}] {}: {}", note.tab, note.title, note.content);
                }
            }
        }
    }
}
