use agent::tools::{
    AddBookmarkTool, AddBookToCollectionTool, AddFeedTool, AddHighlightTool, AddNoteTool,
    CloseReadingSessionTool, CopyFileTool, CreateCollectionTool, CreateHighlightTool,
    FetchFeedTool, FindFilesTool, GetAnnotationsTool, GetBookCollectionsTool, GetBookTool,
    GetBookmarkTool, GetChapterTool, GetCollectionTool, GetCurrentChapterTool,
    GetLibraryStatsTool, GetRandomHighlightTool, GetTocTool, ListArticlesTool, ListBookmarksTool,
    ListBooksTool, ListCollectionsTool, ListFeedsTool, ListHighlightsTool, LsTool,
    OpenReadingSessionTool, ReadFileTool, SearchBooksTool, SearchHighlightsTool, StatTool,
    UpdateBookStatusTool, append_global_turn, new_shared_session,
};
use agent::tools::reader::{
    ReadingSessionState, append_turn, build_reading_context, get_conversation_turns, get_history,
};
use agent::{AgentConfig, ATLAS_BASE_SYSTEM_PROMPT, AtlasAgent};
use abf::ConversationTurn;
use clap::{ArgMatches, Command};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io::{self, Stdout};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tui_components::{ChatMessage, ChatState, ChatView, ToolStatus};
use yoagent::types::{AgentEvent, StreamDelta};

use crate::commands::{AppCommand, AppContext};
use tracing::{debug, info, warn, error};

pub struct Ai;

#[async_trait::async_trait]
impl AppCommand for Ai {
    fn command() -> Command {
        Command::new("ai")
            .about("Chat with Atlas AI assistant")
            .arg(
                clap::Arg::new("model")
                    .long("model")
                    .short('m')
                    .default_value("claude-sonnet-4-20250514")
                    .help("Model to use"),
            )
            .arg(
                clap::Arg::new("provider")
                    .long("provider")
                    .short('p')
                    .default_value("anthropic")
                    .help("Provider: anthropic, openai, openrouter, groq, google, deepseek, mistral, xai, ollama"),
            )
            .arg(
                clap::Arg::new("base-url")
                    .long("base-url")
                    .help("Custom API base URL (for OpenAI-compatible providers)"),
            )
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        let model = matches
            .get_one::<String>("model")
            .cloned()
            .unwrap_or_else(|| "claude-sonnet-4-20250514".to_string());

        let provider = matches
            .get_one::<String>("provider")
            .cloned()
            .unwrap_or_else(|| "anthropic".to_string());

        let base_url = matches.get_one::<String>("base-url").cloned();

        let api_key = match provider.as_str() {
            "anthropic" => std::env::var("ANTHROPIC_API_KEY").unwrap_or_default(),
            "openai" => std::env::var("OPENAI_API_KEY").unwrap_or_default(),
            "openrouter" => std::env::var("OPENROUTER_API_KEY").unwrap_or_default(),
            "google" => std::env::var("GOOGLE_API_KEY").unwrap_or_default(),
            "groq" => std::env::var("GROQ_API_KEY").unwrap_or_default(),
            "deepseek" => std::env::var("DEEPSEEK_API_KEY").unwrap_or_default(),
            "mistral" => std::env::var("MISTRAL_API_KEY").unwrap_or_default(),
            "xai" => std::env::var("XAI_API_KEY").unwrap_or_default(),
            "ollama" => String::new(),
            _ => std::env::var("API_KEY").unwrap_or_default(),
        };

        info!(provider = %provider, model = %model, "starting ai chat");
        let config = AgentConfig { provider, model: model.clone(), api_key, base_url };

        let session = new_shared_session();

        use std::sync::Arc;
        let tools: Vec<Box<dyn yoagent::types::AgentTool>> = vec![
            // Library tools
            Box::new(ListBooksTool::new(Arc::clone(&ctx.book_service))),
            Box::new(GetBookTool::new(Arc::clone(&ctx.book_service))),
            Box::new(SearchBooksTool::new(Arc::clone(&ctx.book_service))),
            Box::new(GetLibraryStatsTool::new(Arc::clone(&ctx.book_service))),
            Box::new(UpdateBookStatusTool::new(Arc::clone(&ctx.book_service))),
            Box::new(ListCollectionsTool::new(Arc::clone(&ctx.collection_service))),
            Box::new(GetCollectionTool::new(Arc::clone(&ctx.collection_service))),
            Box::new(CreateCollectionTool::new(Arc::clone(&ctx.collection_service))),
            Box::new(AddBookToCollectionTool::new(Arc::clone(&ctx.collection_service))),
            Box::new(GetBookCollectionsTool::new(Arc::clone(&ctx.collection_service))),
            Box::new(ListHighlightsTool::new(Arc::clone(&ctx.highlight_service))),
            Box::new(SearchHighlightsTool::new(Arc::clone(&ctx.highlight_service))),
            Box::new(GetRandomHighlightTool::new(Arc::clone(&ctx.highlight_service))),
            Box::new(CreateHighlightTool::new(Arc::clone(&ctx.highlight_service))),
            Box::new(ListFeedsTool::new(Arc::clone(&ctx.feed_service))),
            Box::new(AddFeedTool::new(Arc::clone(&ctx.feed_service))),
            Box::new(FetchFeedTool::new(Arc::clone(&ctx.feed_service))),
            Box::new(ListArticlesTool::new(Arc::clone(&ctx.feed_service))),
            Box::new(ListBookmarksTool::new(Arc::clone(&ctx.bookmark_service))),
            Box::new(AddBookmarkTool::new(Arc::clone(&ctx.bookmark_service))),
            Box::new(GetBookmarkTool::new(Arc::clone(&ctx.bookmark_service))),
            // Filesystem tools
            Box::new(LsTool),
            Box::new(ReadFileTool),
            Box::new(FindFilesTool),
            Box::new(StatTool),
            Box::new(CopyFileTool::new(ctx._config.storage.books_path.clone())),
            // Reading tools
            Box::new(OpenReadingSessionTool(Arc::clone(&session))),
            Box::new(CloseReadingSessionTool(Arc::clone(&session))),
            Box::new(GetCurrentChapterTool(Arc::clone(&session))),
            Box::new(GetChapterTool(Arc::clone(&session))),
            Box::new(GetTocTool(Arc::clone(&session))),
            Box::new(GetAnnotationsTool(Arc::clone(&session))),
            Box::new(AddHighlightTool(Arc::clone(&session))),
            Box::new(AddNoteTool(Arc::clone(&session))),
        ];

        let display_name = model.split('/').last().unwrap_or(&model).to_string();
        info!(display_name = %display_name, tools_count = tools.len(), "launching chat loop");
        if let Err(e) = run_chat(config, tools, display_name, session).await {
            error!(error = %e, "chat loop exited with error");
            eprintln!("Chat error: {}", e);
        }
    }
}

async fn run_chat(
    config: AgentConfig,
    tools: Vec<Box<dyn yoagent::types::AgentTool>>,
    model_name: String,
    session: Arc<Mutex<Option<ReadingSessionState>>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = setup_terminal()?;
    let result = chat_loop(&mut terminal, config, tools, model_name, session).await;
    restore_terminal(&mut terminal)?;
    result
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>, Box<dyn std::error::Error>> {
    debug!("setting up terminal (raw mode + alternate screen)");
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    Ok(Terminal::new(backend)?)
}

fn restore_terminal(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("restoring terminal");
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;
    Ok(())
}

// ============================================================================
// Slash command handling
// ============================================================================

enum SlashCommand {
    NextChapter,
    PrevChapter,
    GotoChapter(usize),
    Chapter,
    History,
    Unknown(String),
}

fn parse_slash_command(input: &str) -> Option<SlashCommand> {
    let input = input.trim();
    if !input.starts_with('/') {
        return None;
    }
    debug!(input = %input, "parsing slash command");
    let parts: Vec<&str> = input[1..].splitn(2, ' ').collect();
    Some(match parts[0] {
        "next-chapter" | "next" => SlashCommand::NextChapter,
        "prev-chapter" | "prev" => SlashCommand::PrevChapter,
        "goto-chapter" | "goto" => {
            let n = parts.get(1).and_then(|s| s.trim().parse::<usize>().ok());
            match n {
                Some(n) => SlashCommand::GotoChapter(n.saturating_sub(1)), // 1-based input
                None => SlashCommand::Unknown(input.to_string()),
            }
        }
        "chapter" => SlashCommand::Chapter,
        "history" => SlashCommand::History,
        _ => SlashCommand::Unknown(input.to_string()),
    })
}

fn handle_slash_command(
    cmd: SlashCommand,
    session: &Arc<Mutex<Option<ReadingSessionState>>>,
    state: &mut ChatState,
    agent: &mut AtlasAgent,
) {
    let mut guard = session.lock().unwrap();
    match cmd {
        SlashCommand::NextChapter => {
            debug!("slash: next-chapter");
            match guard.as_mut() {
                None => {
                    warn!("next-chapter: no active reading session");
                    state.add_message(ChatMessage::SystemInfo {
                        text: "No book is currently open. Ask me to open one.".to_string(),
                    });
                }
                Some(s) => match s.reader.next_chapter() {
                    Ok(true) => {
                        info!(chapter = s.reader.chapter_info().index, "advanced to next chapter");
                        let _ = s.reader.save();
                        push_reader_block(s, state);
                        update_system_prompt(s, agent);
                    }
                    Ok(false) => {
                        debug!("next-chapter: already at last chapter");
                        state.add_message(ChatMessage::SystemInfo {
                            text: "You've reached the last chapter.".to_string(),
                        });
                    }
                    Err(e) => {
                        error!(error = %e, "next-chapter failed");
                        state.add_message(ChatMessage::SystemInfo {
                            text: format!("Error: {}", e),
                        });
                    }
                },
            }
        }
        SlashCommand::PrevChapter => {
            debug!("slash: prev-chapter");
            match guard.as_mut() {
                None => {
                    warn!("prev-chapter: no active reading session");
                    state.add_message(ChatMessage::SystemInfo {
                        text: "No book is currently open. Ask me to open one.".to_string(),
                    });
                }
                Some(s) => match s.reader.prev_chapter() {
                    Ok(true) => {
                        info!(chapter = s.reader.chapter_info().index, "went back to previous chapter");
                        let _ = s.reader.save();
                        push_reader_block(s, state);
                        update_system_prompt(s, agent);
                    }
                    Ok(false) => {
                        debug!("prev-chapter: already at first chapter");
                        state.add_message(ChatMessage::SystemInfo {
                            text: "You're at the first chapter.".to_string(),
                        });
                    }
                    Err(e) => {
                        error!(error = %e, "prev-chapter failed");
                        state.add_message(ChatMessage::SystemInfo {
                            text: format!("Error: {}", e),
                        });
                    }
                },
            }
        }
        SlashCommand::GotoChapter(index) => {
            debug!(index = index, "slash: goto-chapter");
            match guard.as_mut() {
                None => {
                    warn!("goto-chapter: no active reading session");
                    state.add_message(ChatMessage::SystemInfo {
                        text: "No book is currently open. Ask me to open one.".to_string(),
                    });
                }
                Some(s) => {
                    let total = s.reader.chapter_info().total;
                    if index >= total {
                        warn!(index = index, total = total, "goto-chapter: out of range");
                        state.add_message(ChatMessage::SystemInfo {
                            text: format!(
                                "Chapter {} does not exist — book has {} chapters.",
                                index + 1,
                                total
                            ),
                        });
                    } else {
                        match s.reader.goto_chapter(index) {
                            Ok(()) => {
                                info!(chapter = index, "jumped to chapter");
                                let _ = s.reader.save();
                                push_reader_block(s, state);
                                update_system_prompt(s, agent);
                            }
                            Err(e) => {
                                error!(error = %e, chapter = index, "goto-chapter failed");
                                state.add_message(ChatMessage::SystemInfo {
                                    text: format!("Error: {}", e),
                                });
                            }
                        }
                    }
                }
            }
        }
        SlashCommand::Chapter => {
            match guard.as_ref() {
                None => {
                    state.add_message(ChatMessage::SystemInfo {
                        text: "No book is currently open. Ask me to open one.".to_string(),
                    });
                }
                Some(s) => {
                    let info = s.reader.chapter_info();
                    state.add_message(ChatMessage::SystemInfo {
                        text: format!(
                            "Chapter {} of {} — \"{}\"  ({:.1}%)",
                            info.index + 1,
                            info.total,
                            info.title,
                            s.reader.progress() * 100.0,
                        ),
                    });
                }
            }
        }
        SlashCommand::History => {
            match guard.as_ref() {
                None => {
                    state.add_message(ChatMessage::SystemInfo {
                        text: "No book is currently open.".to_string(),
                    });
                }
                Some(s) => match get_history(s) {
                    Ok(convos) => {
                        let current = &s.active_conversation_zip_path;
                        let past: Vec<_> = convos
                            .iter()
                            .filter(|c| &c.zip_path != current)
                            .collect();
                        if past.is_empty() {
                            state.add_message(ChatMessage::SystemInfo {
                                text: "No past sessions for this book yet.".to_string(),
                            });
                        } else {
                            state.add_message(ChatMessage::SystemInfo {
                                text: "Past sessions (newest first):".to_string(),
                            });
                            for (i, c) in past.iter().enumerate() {
                                let pos = c.position_at_open.as_ref()
                                    .map(|p| format!("  {:.0}%", p.progress * 100.0))
                                    .unwrap_or_default();
                                let preview = c.first_user_message.as_deref()
                                    .unwrap_or("(no messages)")
                                    .chars()
                                    .take(60)
                                    .collect::<String>();
                                state.add_message(ChatMessage::SystemInfo {
                                    text: format!(
                                        "  {}. {}{}  — \"{}\"",
                                        i + 1,
                                        &c.created_at[..10],
                                        pos,
                                        preview,
                                    ),
                                });
                            }
                            // Show most recent past session's turns
                            if let Some(last) = past.first() {
                                if let Ok(turns) = get_conversation_turns(s, &last.zip_path) {
                                    state.add_message(ChatMessage::SystemInfo {
                                        text: format!("── Session {} ──", &last.created_at[..16]),
                                    });
                                    for turn in turns {
                                        match turn {
                                            ConversationTurn::UserMessage { text } => {
                                                state.add_message(ChatMessage::User { text });
                                            }
                                            ConversationTurn::AssistantMessage { text } => {
                                                state.add_message(ChatMessage::Assistant {
                                                    text,
                                                    is_streaming: false,
                                                });
                                            }
                                            ConversationTurn::ReaderBlock { chapter_index, chapter_title, progress } => {
                                                state.add_message(ChatMessage::SystemInfo {
                                                    text: format!(
                                                        "📖 Chapter {} — {}  ({:.1}%)",
                                                        chapter_index + 1,
                                                        chapter_title,
                                                        progress * 100.0
                                                    ),
                                                });
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        state.add_message(ChatMessage::SystemInfo {
                            text: format!("Error loading history: {}", e),
                        });
                    }
                },
            }
        }
        SlashCommand::Unknown(cmd) => {
            warn!(cmd = %cmd, "unknown slash command");
            state.add_message(ChatMessage::SystemInfo {
                text: format!(
                    "Unknown command: {}  Available: /next-chapter /prev-chapter /goto-chapter <n> /chapter /history",
                    cmd
                ),
            });
        }
    }
}

fn push_reader_block(s: &mut ReadingSessionState, state: &mut ChatState) {
    let info = s.reader.chapter_info();
    let content = s.reader.chapter_content().unwrap_or_default();
    let progress = s.reader.progress();

    // Append to conversation JSONL
    append_turn(s, ConversationTurn::ReaderBlock {
        chapter_index: info.index,
        chapter_title: info.title.clone(),
        progress,
    });

    state.add_message(ChatMessage::Reader {
        chapter_title: info.title,
        chapter_index: info.index,
        total_chapters: info.total,
        progress,
        content,
    });
}

fn update_system_prompt(s: &ReadingSessionState, agent: &mut AtlasAgent) {
    let reading_ctx = build_reading_context(s);
    agent.set_system_prompt(format!("{}{}", ATLAS_BASE_SYSTEM_PROMPT, reading_ctx));
}

// ============================================================================
// Main chat loop
// ============================================================================

async fn chat_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    config: AgentConfig,
    tools: Vec<Box<dyn yoagent::types::AgentTool>>,
    model_name: String,
    session: Arc<Mutex<Option<ReadingSessionState>>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut state = ChatState::new(model_name);
    let mut agent = AtlasAgent::new(config, tools);
    let mut agent_rx: Option<tokio::sync::mpsc::UnboundedReceiver<AgentEvent>> = None;
    let mut pending_space = false;

    debug!("chat loop started");
    loop {
        terminal.draw(|frame| {
            ChatView::render(frame, frame.area(), &mut state);
        })?;

        tokio::select! {
            result = tokio::task::spawn_blocking(|| {
                if event::poll(Duration::from_millis(50)).unwrap_or(false) {
                    event::read().ok()
                } else {
                    None
                }
            }) => {
                if let Ok(Some(event)) = result {
                    match event {
                        Event::Key(key) => {
                            if state.copy_mode.is_some() {
                                match key.code {
                                    KeyCode::Esc => state.exit_copy_mode(),
                                    KeyCode::Up => state.copy_cursor_up(),
                                    KeyCode::Down => state.copy_cursor_down(),
                                    KeyCode::Char('y') | KeyCode::Enter => {
                                        state.yank_current();
                                        state.exit_copy_mode();
                                    }
                                    _ => {}
                                }
                            } else {
                                match key.code {
                                    KeyCode::Esc => { debug!("key: Esc → exiting"); break; }
                                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => { debug!("key: Ctrl-C → exiting"); break; }
                                    KeyCode::Char('y') if pending_space && !state.is_streaming && state.input_buffer.is_empty() => {
                                        pending_space = false;
                                        state.enter_copy_mode();
                                    }
                                    KeyCode::Enter => {
                                        pending_space = false;
                                        if !state.is_streaming {
                                            let text = state.clear_input();
                                            if !text.is_empty() {
                                                // Check for slash command first
                                                if let Some(cmd) = parse_slash_command(&text) {
                                                    handle_slash_command(cmd, &session, &mut state, &mut agent);
                                                } else {
                                                    info!(len = text.len(), "user submitted message");
                                                    debug!(text = %text, "user message content");
                                                    // Normal conversation turn
                                                    state.add_message(ChatMessage::User { text: text.clone() });

                                                    // Persist user message
                                                    let turn = ConversationTurn::UserMessage { text: text.clone() };
                                                    {
                                                        let guard = session.lock().unwrap();
                                                        if let Some(s) = guard.as_ref() {
                                                            append_turn(s, turn);
                                                        } else {
                                                            append_global_turn(&ConversationTurn::UserMessage { text: text.clone() });
                                                        }
                                                    }
                                                    debug!("sending prompt to agent");
                                                    agent_rx = Some(agent.prompt(&text).await);
                                                    state.is_streaming = true;
                                                }
                                            }
                                        }
                                    }
                                    KeyCode::Backspace => {
                                        pending_space = false;
                                        if !state.is_streaming {
                                            state.input_buffer.pop();
                                        }
                                    }
                                    KeyCode::Char(' ') if !state.is_streaming => {
                                        if !state.input_buffer.is_empty() {
                                            state.input_buffer.push(' ');
                                        }
                                        pending_space = true;
                                    }
                                    KeyCode::Char(c) => {
                                        pending_space = false;
                                        if !state.is_streaming {
                                            state.input_buffer.push(c);
                                        }
                                    }
                                    KeyCode::Up => { pending_space = false; state.scroll_up(1); }
                                    KeyCode::Down => { pending_space = false; state.scroll_down(1); }
                                    KeyCode::PageUp => { pending_space = false; state.scroll_up(10); }
                                    KeyCode::PageDown => { pending_space = false; state.scroll_down(10); }
                                    KeyCode::End => { pending_space = false; state.scroll_to_bottom(); }
                                    _ => { pending_space = false; }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            Some(event) = async {
                if let Some(rx) = agent_rx.as_mut() {
                    rx.recv().await
                } else {
                    std::future::pending::<Option<AgentEvent>>().await
                }
            } => {
                match event {
                    AgentEvent::MessageUpdate { delta: StreamDelta::Text { delta }, .. } => {
                        debug!(bytes = delta.len(), "stream delta received");
                        state.append_to_streaming(&delta);
                    }
                    AgentEvent::ToolExecutionStart { tool_name, args, .. } => {
                        info!(tool = %tool_name, "tool execution started");
                        debug!(tool = %tool_name, args = %args, "tool args");
                        let input_summary = if let Some(obj) = args.as_object() {
                            obj.iter()
                                .map(|(k, v)| format!("{}: {}", k, v))
                                .collect::<Vec<_>>()
                                .join(", ")
                        } else {
                            args.to_string()
                        };
                        state.add_message(ChatMessage::ToolExecution {
                            name: tool_name,
                            input_summary,
                            output_summary: String::new(),
                            status: ToolStatus::Running,
                        });
                    }
                    AgentEvent::ToolExecutionEnd { result, is_error, .. } => {
                        if is_error {
                            warn!("tool execution ended with error");
                        } else {
                            debug!("tool execution completed ok");
                        }
                        if let Some(ChatMessage::ToolExecution { output_summary, status, .. }) =
                            state.messages.iter_mut().rev().find(|m| matches!(m, ChatMessage::ToolExecution { .. }))
                        {
                            let full = result.content.iter()
                                .filter_map(|c| {
                                    if let yoagent::types::Content::Text { text: t } = c {
                                        Some(t.as_str())
                                    } else {
                                        None
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join(" ");
                            *output_summary = if full.len() > 120 {
                                format!("{}…", &full[..120])
                            } else {
                                full
                            };
                            *status = if is_error { ToolStatus::Error } else { ToolStatus::Done };
                        }

                        // After open/close session tool, update system prompt
                        {
                            let guard = session.lock().unwrap();
                            if let Some(s) = guard.as_ref() {
                                let reading_ctx = build_reading_context(s);
                                drop(guard);
                                agent.set_system_prompt(format!("{}{}", ATLAS_BASE_SYSTEM_PROMPT, reading_ctx));
                            } else {
                                drop(guard);
                                agent.set_system_prompt(ATLAS_BASE_SYSTEM_PROMPT.to_string());
                            }
                        }
                    }
                    AgentEvent::AgentEnd { .. } => {
                        info!("agent stream ended");
                        // Collect full assistant response and persist it
                        let assistant_text = state.messages.iter().rev()
                            .find_map(|m| {
                                if let ChatMessage::Assistant { text, .. } = m {
                                    Some(text.clone())
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_default();

                        if !assistant_text.is_empty() {
                            let turn = ConversationTurn::AssistantMessage { text: assistant_text };
                            let guard = session.lock().unwrap();
                            if let Some(s) = guard.as_ref() {
                                append_turn(s, turn);
                            } else {
                                append_global_turn(&turn);
                            }
                        }

                        state.finish_streaming();
                        agent_rx = None;
                    }
                    _ => {}
                }
            }
        }
    }

    debug!("chat loop exited, saving reading position if session active");
    // On exit: save reading position if a session is active
    let guard = session.lock().unwrap();
    if let Some(s) = guard.as_ref() {
        info!("saving reading session on exit");
        let _ = s.reader.save();
    }

    Ok(())
}
