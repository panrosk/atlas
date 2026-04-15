use abf::annotations::{Highlight, Note};
use abf::container::open_abf_unchecked;
use abf::manifest::AbfManifest;
use chrono::Utc;
use clap::{ArgMatches, Command};
use inquire::Text;
use uuid::Uuid;

use crate::commands::{AppCommand, AppContext};

pub struct Annotations {}

fn toc_files(manifest: &AbfManifest) -> Vec<String> {
    let fd = &manifest.format_data;
    if let Some(epub) = &fd.epub {
        return epub.toc.iter().map(|e| e.file.clone()).collect();
    }
    if let Some(pdf) = &fd.pdf {
        return pdf.toc.iter().map(|e| e.file.clone()).collect();
    }
    if let Some(rss) = &fd.rss {
        return rss.toc.iter().map(|e| e.file.clone()).collect();
    }
    if let Some(web) = &fd.web {
        return web.toc.iter().map(|e| e.file.clone()).collect();
    }
    vec![]
}

impl Annotations {
    fn open(file: &str) -> Result<abf::AbfHandle, anyhow::Error> {
        open_abf_unchecked(std::path::Path::new(file))
    }

    fn pick_chapter(manifest: &AbfManifest, given: Option<&String>) -> Option<String> {
        if let Some(f) = given {
            return Some(f.clone());
        }
        let options = {
            let files = toc_files(manifest);
            if files.is_empty() {
                vec!["content/ch-000.md".to_string()]
            } else {
                files
            }
        };
        inquire::Select::new("Chapter file:", options).prompt().ok()
    }

    // ---- highlights ----

    async fn highlights_list(file: &str) {
        match Self::open(file) {
            Err(e) => eprintln!("Error opening ABF: {}", e),
            Ok(handle) => match handle.read_annotations() {
                Err(e) => eprintln!("Error reading annotations: {}", e),
                Ok(store) => {
                    if store.highlights.is_empty() {
                        println!("No highlights.");
                    } else {
                        println!("{} highlight(s):\n", store.highlights.len());
                        for h in &store.highlights {
                            println!("  [{}]", h.id);
                            println!("  file : {}", h.file);
                            println!("  range: {}..{}", h.start, h.end);
                            println!("  text : {}", h.text);
                            println!("  date : {}", h.created_at);
                            println!();
                        }
                    }
                }
            },
        }
    }

    async fn highlights_add(file: &str, matches: &ArgMatches) {
        let handle = match Self::open(file) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("Error opening ABF: {}", e);
                return;
            }
        };

        let chapter_file = match Self::pick_chapter(
            handle.read_manifest(),
            matches.get_one::<String>("file"),
        ) {
            Some(f) => f,
            None => return,
        };

        let text = match matches
            .get_one::<String>("text")
            .cloned()
            .or_else(|| Text::new("Quoted text:").prompt().ok())
        {
            Some(t) if !t.is_empty() => t,
            _ => {
                eprintln!("Text is required.");
                return;
            }
        };

        let start: usize = matches
            .get_one::<String>("start")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let end: usize = matches
            .get_one::<String>("end")
            .and_then(|s| s.parse().ok())
            .unwrap_or(start + text.len());

        let h = Highlight {
            id: Uuid::new_v4().to_string(),
            file: chapter_file,
            start,
            end,
            text,
            created_at: Utc::now().to_rfc3339(),
        };

        match handle.add_highlight(h) {
            Ok(()) => println!("Highlight added."),
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    async fn highlights_delete(file: &str, matches: &ArgMatches) {
        let handle = match Self::open(file) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("Error opening ABF: {}", e);
                return;
            }
        };

        let id = if let Some(id) = matches.get_one::<String>("id") {
            id.clone()
        } else {
            match handle.read_annotations() {
                Err(e) => {
                    eprintln!("Error: {}", e);
                    return;
                }
                Ok(store) => {
                    if store.highlights.is_empty() {
                        println!("No highlights to delete.");
                        return;
                    }
                    let ids: Vec<String> = store.highlights.iter().map(|h| h.id.clone()).collect();
                    let options: Vec<String> = store
                        .highlights
                        .iter()
                        .map(|h| {
                            format!(
                                "{} — {}",
                                &h.id[..8],
                                h.text.chars().take(60).collect::<String>()
                            )
                        })
                        .collect();
                    match inquire::Select::new("Select highlight to delete:", options).prompt() {
                        Ok(sel) => {
                            let idx = store
                                .highlights
                                .iter()
                                .position(|h| sel.starts_with(&h.id[..8]))
                                .unwrap_or(0);
                            ids[idx].clone()
                        }
                        Err(_) => return,
                    }
                }
            }
        };

        match handle.delete_highlight(&id) {
            Ok(true) => println!("Highlight deleted."),
            Ok(false) => println!("No highlight found with id: {}", id),
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    // ---- notes ----

    async fn notes_list(file: &str) {
        match Self::open(file) {
            Err(e) => eprintln!("Error opening ABF: {}", e),
            Ok(handle) => match handle.read_annotations() {
                Err(e) => eprintln!("Error reading annotations: {}", e),
                Ok(store) => {
                    if store.notes.is_empty() {
                        println!("No notes.");
                    } else {
                        println!("{} note(s):\n", store.notes.len());
                        for n in &store.notes {
                            println!("  [{}]", n.id);
                            println!("  file : {}", n.file);
                            println!("  range: {}..{}", n.start, n.end);
                            println!("  text : {}", n.text);
                            println!("  body : {}", n.body);
                            println!("  date : {}", n.created_at);
                            println!();
                        }
                    }
                }
            },
        }
    }

    async fn notes_add(file: &str, matches: &ArgMatches) {
        let handle = match Self::open(file) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("Error opening ABF: {}", e);
                return;
            }
        };

        let chapter_file = match Self::pick_chapter(
            handle.read_manifest(),
            matches.get_one::<String>("file"),
        ) {
            Some(f) => f,
            None => return,
        };

        let text = match matches
            .get_one::<String>("text")
            .cloned()
            .or_else(|| Text::new("Quoted text (passage the note refers to):").prompt().ok())
        {
            Some(t) if !t.is_empty() => t,
            _ => {
                eprintln!("Text is required.");
                return;
            }
        };

        let body = match matches
            .get_one::<String>("body")
            .cloned()
            .or_else(|| Text::new("Note body:").prompt().ok())
        {
            Some(b) if !b.is_empty() => b,
            _ => {
                eprintln!("Note body is required.");
                return;
            }
        };

        let start: usize = matches
            .get_one::<String>("start")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let end: usize = matches
            .get_one::<String>("end")
            .and_then(|s| s.parse().ok())
            .unwrap_or(start + text.len());

        let note = Note {
            id: Uuid::new_v4().to_string(),
            file: chapter_file,
            start,
            end,
            text,
            body,
            created_at: Utc::now().to_rfc3339(),
        };

        match handle.add_note(note) {
            Ok(()) => println!("Note added."),
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    async fn notes_edit(file: &str, matches: &ArgMatches) {
        let handle = match Self::open(file) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("Error opening ABF: {}", e);
                return;
            }
        };

        let id = if let Some(id) = matches.get_one::<String>("id") {
            id.clone()
        } else {
            match handle.read_annotations() {
                Err(e) => {
                    eprintln!("Error: {}", e);
                    return;
                }
                Ok(store) => {
                    if store.notes.is_empty() {
                        println!("No notes to edit.");
                        return;
                    }
                    let ids: Vec<String> = store.notes.iter().map(|n| n.id.clone()).collect();
                    let options: Vec<String> = store
                        .notes
                        .iter()
                        .map(|n| {
                            format!(
                                "{} — {}",
                                &n.id[..8],
                                n.text.chars().take(60).collect::<String>()
                            )
                        })
                        .collect();
                    match inquire::Select::new("Select note to edit:", options).prompt() {
                        Ok(sel) => {
                            let idx = store
                                .notes
                                .iter()
                                .position(|n| sel.starts_with(&n.id[..8]))
                                .unwrap_or(0);
                            ids[idx].clone()
                        }
                        Err(_) => return,
                    }
                }
            }
        };

        let new_body = match matches.get_one::<String>("body").cloned().or_else(|| {
            Text::new("New note body:").prompt().ok()
        }) {
            Some(b) => b,
            None => return,
        };

        match handle.update_note_body(&id, new_body) {
            Ok(true) => println!("Note updated."),
            Ok(false) => println!("No note found with id: {}", id),
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    async fn notes_delete(file: &str, matches: &ArgMatches) {
        let handle = match Self::open(file) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("Error opening ABF: {}", e);
                return;
            }
        };

        let id = if let Some(id) = matches.get_one::<String>("id") {
            id.clone()
        } else {
            match handle.read_annotations() {
                Err(e) => {
                    eprintln!("Error: {}", e);
                    return;
                }
                Ok(store) => {
                    if store.notes.is_empty() {
                        println!("No notes to delete.");
                        return;
                    }
                    let ids: Vec<String> = store.notes.iter().map(|n| n.id.clone()).collect();
                    let options: Vec<String> = store
                        .notes
                        .iter()
                        .map(|n| {
                            format!(
                                "{} — {}",
                                &n.id[..8],
                                n.text.chars().take(60).collect::<String>()
                            )
                        })
                        .collect();
                    match inquire::Select::new("Select note to delete:", options).prompt() {
                        Ok(sel) => {
                            let idx = store
                                .notes
                                .iter()
                                .position(|n| sel.starts_with(&n.id[..8]))
                                .unwrap_or(0);
                            ids[idx].clone()
                        }
                        Err(_) => return,
                    }
                }
            }
        };

        match handle.delete_note(&id) {
            Ok(true) => println!("Note deleted."),
            Ok(false) => println!("No note found with id: {}", id),
            Err(e) => eprintln!("Error: {}", e),
        }
    }
}

fn file_arg() -> clap::Arg {
    clap::Arg::new("abf-file")
        .help("Path to the .abf book file")
        .required(true)
        .index(1)
}

fn optional_id() -> clap::Arg {
    clap::arg!(--id <ID> "Annotation ID (skips interactive selection)").required(false)
}

fn text_arg() -> clap::Arg {
    clap::arg!(--text <TEXT> "Quoted text the annotation refers to").required(false)
}

fn file_chapter_arg() -> clap::Arg {
    clap::arg!(--file <FILE> "Chapter file path inside the ABF (e.g. content/ch-002.md)")
        .required(false)
}

fn start_end_args() -> [clap::Arg; 2] {
    [
        clap::arg!(--start <START> "Start byte offset").required(false),
        clap::arg!(--end <END> "End byte offset").required(false),
    ]
}

#[async_trait::async_trait]
impl AppCommand for Annotations {
    fn command() -> Command {
        Command::new("annotations")
            .about("Manage highlights and notes inside an ABF book file")
            .subcommand_required(true)
            .arg_required_else_help(true)
            // ---- highlights ----
            .subcommand(
                Command::new("highlights")
                    .about("Manage highlights")
                    .subcommand_required(true)
                    .arg_required_else_help(true)
                    .subcommand(
                        Command::new("list")
                            .about("List all highlights in an ABF file")
                            .arg(file_arg()),
                    )
                    .subcommand(
                        Command::new("add")
                            .about("Add a highlight to an ABF file")
                            .arg(file_arg())
                            .arg(file_chapter_arg())
                            .arg(text_arg())
                            .args(start_end_args()),
                    )
                    .subcommand(
                        Command::new("delete")
                            .about("Delete a highlight from an ABF file")
                            .arg(file_arg())
                            .arg(optional_id()),
                    ),
            )
            // ---- notes ----
            .subcommand(
                Command::new("notes")
                    .about("Manage notes")
                    .subcommand_required(true)
                    .arg_required_else_help(true)
                    .subcommand(
                        Command::new("list")
                            .about("List all notes in an ABF file")
                            .arg(file_arg()),
                    )
                    .subcommand(
                        Command::new("add")
                            .about("Add a note to an ABF file")
                            .arg(file_arg())
                            .arg(file_chapter_arg())
                            .arg(text_arg())
                            .arg(
                                clap::arg!(--body <BODY> "Note body text")
                                    .required(false),
                            )
                            .args(start_end_args()),
                    )
                    .subcommand(
                        Command::new("edit")
                            .about("Edit the body of an existing note")
                            .arg(file_arg())
                            .arg(optional_id())
                            .arg(
                                clap::arg!(--body <BODY> "New note body")
                                    .required(false),
                            ),
                    )
                    .subcommand(
                        Command::new("delete")
                            .about("Delete a note from an ABF file")
                            .arg(file_arg())
                            .arg(optional_id()),
                    ),
            )
    }

    async fn handle(_ctx: AppContext, matches: &ArgMatches) {
        match matches.subcommand() {
            Some(("highlights", sub)) => match sub.subcommand() {
                Some(("list", m)) => {
                    let file = m.get_one::<String>("abf-file").unwrap();
                    Self::highlights_list(file).await;
                }
                Some(("add", m)) => {
                    let file = m.get_one::<String>("abf-file").unwrap().clone();
                    Self::highlights_add(&file, m).await;
                }
                Some(("delete", m)) => {
                    let file = m.get_one::<String>("abf-file").unwrap().clone();
                    Self::highlights_delete(&file, m).await;
                }
                _ => {}
            },
            Some(("notes", sub)) => match sub.subcommand() {
                Some(("list", m)) => {
                    let file = m.get_one::<String>("abf-file").unwrap();
                    Self::notes_list(file).await;
                }
                Some(("add", m)) => {
                    let file = m.get_one::<String>("abf-file").unwrap().clone();
                    Self::notes_add(&file, m).await;
                }
                Some(("edit", m)) => {
                    let file = m.get_one::<String>("abf-file").unwrap().clone();
                    Self::notes_edit(&file, m).await;
                }
                Some(("delete", m)) => {
                    let file = m.get_one::<String>("abf-file").unwrap().clone();
                    Self::notes_delete(&file, m).await;
                }
                _ => {}
            },
            _ => {}
        }
    }
}
