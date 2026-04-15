mod components;
mod icons;
mod setup;
mod style;
mod theme;

use std::collections::HashMap;
use std::sync::Arc;

use books::domain::book::Book;
use books::domain::collection::Collection;
use books::services::book::ListBooksOptions;
use books::{BookService, BookSqlite, CollectionService, CollectionSqlite, LocalFileStorage};
use components::feeds::{Feeds, FeedsMessage};
use components::infinite_library::{InfiniteLibrary, InfiniteLibraryMessage, ZOOM_MAX, ZOOM_MIN, ZOOM_STEP};
use components::library::{Library, LibraryMessage};
use components::reader::Reader;
use feeds::{ArticleSummary, FeedMetadata, FeedService, FeedSqlite};
use iced::keyboard;
use iced::widget::image::Handle;
use iced::widget::{container, text};
use iced::{Element, Length, Size, Subscription, Task, Theme};
use shared::config::domain::Config;
use theme::{ThemeColors, ThemeMode};
use tokio::sync::Mutex;

use crate::components::layout::{Layout, NavigationMessage};
use crate::setup::Setup;

type SharedBookService = Arc<Mutex<BookService<BookSqlite, LocalFileStorage>>>;
type SharedCollectionService = Arc<Mutex<CollectionService<CollectionSqlite>>>;
type SharedFeedService = Arc<FeedService<FeedSqlite>>;

fn main() -> iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("ATLAS_LOG")
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("atlas desktop starting");

    iced::daemon(AtlasState::new, AtlasState::update, AtlasState::view)
        .subscription(AtlasState::subscription)
        .theme(|state: &AtlasState, _| match state {
            AtlasState::Ready(atlas) => match atlas.theme_mode {
                ThemeMode::Light => Theme::Light,
                ThemeMode::Dark => Theme::Dark,
            },
            _ => Theme::Light,
        })
        .title(|state: &AtlasState, window| state.title(window))
        .run()
}

struct Atlas {
    _config: Config,
    _service: SharedBookService,
    _collection_service: SharedCollectionService,
    feed_service: SharedFeedService,
    library: Library,
    feeds: Feeds,
    collections: Vec<Collection>,
    main_window: iced::window::Id,
    readers: HashMap<iced::window::Id, (String, Reader)>,
    active_view: NavigationMessage,
    zoom: f32,
    window_width: f32,
    theme_mode: ThemeMode,
}

enum AtlasState {
    Loading { main_window: iced::window::Id },
    Ready(Atlas),
    Errored(String),
}

impl std::fmt::Debug for AtlasState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AtlasState::Loading { .. } => write!(f, "AtlasState::Loading"),
            AtlasState::Ready(_) => write!(f, "AtlasState::Ready(...)"),
            AtlasState::Errored(e) => write!(f, "AtlasState::Errored({e})"),
        }
    }
}

#[derive(Clone)]
enum Message {
    Opened(Result<(Config, SharedBookService, SharedCollectionService, SharedFeedService), String>),
    BooksLoaded(Result<Vec<Book>, String>),
    CollectionsLoaded(Result<Vec<Collection>, String>),
    FeedsLoaded(Result<Vec<FeedMetadata>, String>),
    ArticlesLoaded(Result<(Vec<ArticleSummary>, Vec<String>), String>),
    Navigation(NavigationMessage),
    Library(LibraryMessage),
    Feeds(FeedsMessage),
    InfiniteLibrary(InfiniteLibraryMessage),
    Reader(iced::window::Id, components::reader::ReaderMessage),
    ReaderWindowOpened(iced::window::Id, Book),
    ArticleWindowOpened(iced::window::Id, std::path::PathBuf, String),
    WindowClosed(iced::window::Id),
    WindowResized(iced::window::Id, Size),
    KeyboardEvent(keyboard::Event),
    ToggleTheme,
}

impl std::fmt::Debug for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Message::Opened(Ok(_)) => write!(f, "Message::Opened(Ok(...))"),
            Message::Opened(Err(e)) => write!(f, "Message::Opened(Err({e}))"),
            Message::BooksLoaded(Ok(books)) => {
                write!(f, "Message::BooksLoaded(Ok({} books))", books.len())
            }
            Message::BooksLoaded(Err(e)) => write!(f, "Message::BooksLoaded(Err({e}))"),
            Message::CollectionsLoaded(Ok(cols)) => {
                write!(f, "Message::CollectionsLoaded(Ok({} collections))", cols.len())
            }
            Message::CollectionsLoaded(Err(e)) => write!(f, "Message::CollectionsLoaded(Err({e}))"),
            Message::FeedsLoaded(Ok(feeds)) => {
                write!(f, "Message::FeedsLoaded(Ok({} feeds))", feeds.len())
            }
            Message::FeedsLoaded(Err(e)) => write!(f, "Message::FeedsLoaded(Err({e}))"),
            Message::ArticlesLoaded(Ok((articles, _))) => {
                write!(f, "Message::ArticlesLoaded(Ok({} articles))", articles.len())
            }
            Message::ArticlesLoaded(Err(e)) => write!(f, "Message::ArticlesLoaded(Err({e}))"),
            Message::Navigation(msg) => write!(f, "Message::Navigation({msg:?})"),
            Message::Library(msg) => write!(f, "Message::Library({msg:?})"),
            Message::Feeds(msg) => write!(f, "Message::Feeds({msg:?})"),
            Message::InfiniteLibrary(msg) => write!(f, "Message::InfiniteLibrary({msg:?})"),
            Message::Reader(id, msg) => write!(f, "Message::Reader({id:?}, {msg:?})"),
            Message::ReaderWindowOpened(id, _) => {
                write!(f, "Message::ReaderWindowOpened({id:?})")
            }
            Message::ArticleWindowOpened(id, _, title) => {
                write!(f, "Message::ArticleWindowOpened({id:?}, {title:?})")
            }
            Message::WindowClosed(id) => write!(f, "Message::WindowClosed({id:?})"),
            Message::WindowResized(id, size) => write!(f, "Message::WindowResized({id:?}, {size:?})"),
            Message::KeyboardEvent(_) => write!(f, "Message::KeyboardEvent(...)"),
            Message::ToggleTheme => write!(f, "Message::ToggleTheme"),
        }
    }
}

impl AtlasState {
    fn new() -> (Self, Task<Message>) {
        let (main_id, open_task) = iced::window::open(iced::window::Settings {
            size: Size::new(1100.0, 720.0),
            position: iced::window::Position::Centered,
            ..Default::default()
        });

        let boot_task = Task::perform(
            async {
                let config = Setup::setup_config(None).await.map_err(|e| e.to_string())?;
                let (service, col_service, feed_service) = Setup::setup_services(&config)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok((
                    config,
                    Arc::new(Mutex::new(service)),
                    Arc::new(Mutex::new(col_service)),
                    Arc::new(feed_service),
                ))
            },
            Message::Opened,
        );

        (
            Self::Loading { main_window: main_id },
            Task::batch([open_task.discard(), boot_task]),
        )
    }

    fn title(&self, window: iced::window::Id) -> String {
        match self {
            AtlasState::Ready(atlas) => {
                if let Some((title, _)) = atlas.readers.get(&window) {
                    title.clone()
                } else {
                    "Atlas".to_string()
                }
            }
            _ => "Atlas".to_string(),
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened(Ok((config, service, col_service, feed_service))) => {
                let svc = Arc::clone(&service);
                let col_svc = Arc::clone(&col_service);
                let feed_svc = Arc::clone(&feed_service);
                let main_window = match self {
                    AtlasState::Loading { main_window } => *main_window,
                    _ => iced::window::Id::unique(),
                };
                let theme_mode = ThemeMode::default();
                *self = Self::Ready(Atlas {
                    _config: config,
                    _service: service,
                    _collection_service: col_service,
                    feed_service: feed_service,
                    library: Library::new(1100.0 - 270.0, theme_mode),
                    feeds: Feeds::new(theme_mode),
                    collections: vec![],
                    main_window,
                    readers: HashMap::new(),
                    active_view: NavigationMessage::GoToLibrary,
                    zoom: 1.0,
                    window_width: 1100.0,
                    theme_mode,
                });
                let books_task = Task::perform(
                    async move {
                        svc.lock()
                            .await
                            .list_books(ListBooksOptions::default())
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::BooksLoaded,
                );
                let cols_task = Task::perform(
                    async move {
                        col_svc
                            .lock()
                            .await
                            .list_all_collections()
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::CollectionsLoaded,
                );
                let feeds_task = Task::perform(
                    async move {
                        feed_svc.list_feeds().await.map_err(|e| e.to_string())
                    },
                    Message::FeedsLoaded,
                );
                Task::batch([books_task, cols_task, feeds_task])
            }
            Message::Opened(Err(e)) => {
                *self = Self::Errored(e);
                Task::none()
            }
            Message::BooksLoaded(Ok(books)) => {
                if let Self::Ready(atlas) = self {
                    tracing::info!("loaded {} books", books.len());
                    let book_covers: Vec<(Book, Option<Handle>)> = books
                        .into_iter()
                        .map(|b| {
                            let cover = b
                                .metadata
                                .cover_path
                                .as_ref()
                                .and_then(|p| std::fs::read(p).ok())
                                .map(Handle::from_bytes);
                            (b, cover)
                        })
                        .collect();
                    atlas.library.set_books(book_covers);
                }
                Task::none()
            }
            Message::BooksLoaded(Err(e)) => {
                tracing::error!("failed to load books: {e}");
                Task::none()
            }
            Message::CollectionsLoaded(Ok(collections)) => {
                if let Self::Ready(atlas) = self {
                    tracing::info!("loaded {} collections", collections.len());
                    atlas.collections = collections;
                }
                Task::none()
            }
            Message::CollectionsLoaded(Err(e)) => {
                tracing::error!("failed to load collections: {e}");
                Task::none()
            }
            Message::FeedsLoaded(Ok(feeds)) => {
                if let Self::Ready(atlas) = self {
                    tracing::info!("loaded {} feeds", feeds.len());
                    atlas.feeds.set_feeds(feeds);
                }
                Task::none()
            }
            Message::FeedsLoaded(Err(e)) => {
                tracing::error!("failed to load feeds: {e}");
                Task::none()
            }
            Message::ArticlesLoaded(Ok((articles, read_ids))) => {
                if let Self::Ready(atlas) = self {
                    atlas.feeds.set_articles(articles, read_ids);
                }
                Task::none()
            }
            Message::ArticlesLoaded(Err(e)) => {
                tracing::error!("failed to load articles: {e}");
                Task::none()
            }
            Message::Navigation(msg @ (NavigationMessage::GoToLibrary | NavigationMessage::GoToFeeds | NavigationMessage::GoToBookmarks)) => {
                if let Self::Ready(atlas) = self {
                    atlas.active_view = msg;
                }
                Task::none()
            }
            Message::Library(msg) => {
                if let Self::Ready(atlas) = self {
                    match atlas.library.update(msg) {
                        Some(LibraryMessage::OpenBook(book)) => {
                            return Self::open_reader_window(book);
                        }
                        _ => {}
                    }
                }
                Task::none()
            }
            Message::Feeds(msg) => {
                if let Self::Ready(atlas) = self {
                    match &msg {
                        FeedsMessage::SourceSelected(Some(slug)) => {
                            let slug = slug.clone();
                            let svc = Arc::clone(&atlas.feed_service);
                            atlas.feeds.update(msg);
                            return Task::perform(
                                async move {
                                    let articles = svc
                                        .list_articles(&slug)
                                        .map_err(|e| e.to_string())?;
                                    let read_ids = svc
                                        .get_read_ids(&slug)
                                        .await
                                        .map_err(|e| e.to_string())?;
                                    Ok((articles, read_ids))
                                },
                                Message::ArticlesLoaded,
                            );
                        }
                        FeedsMessage::SourceSelected(None) => {
                            atlas.feeds.update(msg);
                        }
                        FeedsMessage::ArticleSelected(i) => {
                            let index = *i;
                            if let Some(article) = atlas.feeds.articles.get(index) {
                                let path = article.abf_path.clone();
                                let article_title = article.title.clone();
                                let slug = atlas.feeds.active_source.clone().unwrap_or_default();
                                let article_id = article.id.clone();
                                let svc = Arc::clone(&atlas.feed_service);
                                let mark_read_task = Task::perform(
                                    async move {
                                        let _ = svc.mark_read(&slug, &article_id).await;
                                        Ok::<(), String>(())
                                    },
                                    |_| Message::ArticlesLoaded(Ok((vec![], vec![]))),
                                );
                                let open_task = Self::open_article_window(path, article_title);
                                return Task::batch([mark_read_task, open_task]);
                            }
                        }
                    }
                }
                Task::none()
            }
            Message::InfiniteLibrary(msg) => {
                if let Self::Ready(atlas) = self {
                    let books_ref: Vec<(Book, Option<Handle>)> = atlas.library.books.clone();
                    match InfiniteLibrary::new(&books_ref, 0.0, atlas.zoom, atlas.theme_mode).update(msg) {
                        Some(InfiniteLibraryMessage::OpenBook(book)) => {
                            return Self::open_reader_window(book);
                        }
                        Some(InfiniteLibraryMessage::ZoomIn) => {
                            atlas.zoom = (atlas.zoom + ZOOM_STEP).min(ZOOM_MAX);
                        }
                        Some(InfiniteLibraryMessage::ZoomOut) => {
                            atlas.zoom = (atlas.zoom - ZOOM_STEP).max(ZOOM_MIN);
                        }
                        None => {}
                    }
                }
                Task::none()
            }
            Message::ReaderWindowOpened(id, book) => {
                if let Self::Ready(atlas) = self {
                    let title = book.title.clone();
                    match Reader::open(book) {
                        Ok(reader) => {
                            atlas.readers.insert(id, (title, reader));
                        }
                        Err(e) => {
                            tracing::error!("failed to open book: {e}");
                            return iced::window::close(id);
                        }
                    }
                }
                Task::none()
            }
            Message::ArticleWindowOpened(id, path, title) => {
                if let Self::Ready(atlas) = self {
                    match Reader::open_abf(path, title.clone(), None) {
                        Ok(reader) => {
                            atlas.readers.insert(id, (title, reader));
                        }
                        Err(e) => {
                            tracing::error!("failed to open article: {e}");
                            return iced::window::close(id);
                        }
                    }
                }
                Task::none()
            }
            Message::Reader(id, components::reader::ReaderMessage::Close) => {
                if let Self::Ready(atlas) = self {
                    atlas.readers.remove(&id);
                }
                iced::window::close(id)
            }
            Message::Reader(id, msg) => {
                if let Self::Ready(atlas) = self {
                    if let Some((_, reader)) = atlas.readers.get_mut(&id) {
                        return reader.update(msg).map(move |m| Message::Reader(id, m));
                    }
                }
                Task::none()
            }
            Message::WindowResized(id, size) => {
                if let Self::Ready(atlas) = self {
                    if id == atlas.main_window {
                        atlas.window_width = size.width;
                        atlas.library.width = size.width - 270.0;
                    }
                }
                Task::none()
            }
            Message::WindowClosed(id) => {
                if let Self::Ready(atlas) = self {
                    atlas.readers.remove(&id);
                    if id == atlas.main_window {
                        return iced::exit();
                    }
                }
                Task::none()
            }
            Message::KeyboardEvent(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                if let Self::Ready(atlas) = self {
                    if false
                        && modifiers.command()
                    {
                        match &key {
                            keyboard::Key::Character(s) if s == "=" || s == "+" => {
                                atlas.zoom = (atlas.zoom + ZOOM_STEP).min(ZOOM_MAX);
                            }
                            keyboard::Key::Character(s) if s == "-" || s == "_" => {
                                atlas.zoom = (atlas.zoom - ZOOM_STEP).max(ZOOM_MIN);
                            }
                            _ => {}
                        }
                    }
                    // Escape closes panels
                    if matches!(key, keyboard::Key::Named(keyboard::key::Named::Escape)) {
                        atlas.library.selected_book = None;
                        atlas.library.show_add_panel = false;
                    }
                }
                Task::none()
            }
            Message::KeyboardEvent(_) => Task::none(),
            Message::ToggleTheme => {
                if let Self::Ready(atlas) = self {
                    atlas.theme_mode = atlas.theme_mode.toggle();
                    atlas.library.theme_mode = atlas.theme_mode;
                    atlas.feeds.theme_mode = atlas.theme_mode;
                }
                Task::none()
            }
        }
    }

    fn open_reader_window(book: Book) -> Task<Message> {
        tracing::info!("opening book in new window: {}", book.title);
        let (id, open_task) = iced::window::open(iced::window::Settings {
            size: Size::new(900.0, 650.0),
            position: iced::window::Position::Default,
            ..Default::default()
        });
        let book = std::cell::Cell::new(Some(book));
        open_task.map(move |_| {
            Message::ReaderWindowOpened(id, book.take().expect("book taken once"))
        })
    }

    fn open_article_window(path: std::path::PathBuf, title: String) -> Task<Message> {
        tracing::info!("opening article in new window: {}", title);
        let (id, open_task) = iced::window::open(iced::window::Settings {
            size: Size::new(900.0, 650.0),
            position: iced::window::Position::Default,
            ..Default::default()
        });
        open_task.map(move |_| Message::ArticleWindowOpened(id, path.clone(), title.clone()))
    }

    fn subscription(&self) -> Subscription<Message> {
        let window_close = iced::window::close_events().map(Message::WindowClosed);
        let window_resize = iced::window::resize_events().map(|(id, size)| Message::WindowResized(id, size));
        let keyboard = keyboard::listen().map(|event| Message::KeyboardEvent(event));
        Subscription::batch([window_close, window_resize, keyboard])
    }

    fn view(&self, window: iced::window::Id) -> Element<'_, Message> {
        match self {
            AtlasState::Ready(atlas) => {
                if let Some((_, reader)) = atlas.readers.get(&window) {
                    return reader.view().map(move |m| Message::Reader(window, m));
                }

                let content: Element<_> = match &atlas.active_view {
                    NavigationMessage::GoToLibrary => atlas
                        .library
                        .view()
                        .map(Message::Library),
                    NavigationMessage::GoToFeeds => atlas
                        .feeds
                        .view(atlas.theme_mode)
                        .map(Message::Feeds),
                    NavigationMessage::GoToBookmarks => {
                        container(
                            text("Bookmarks")
                                .size(32)
                                .color(ThemeColors::from_mode(atlas.theme_mode).on_surface_variant),
                        )
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .center(Length::Fill)
                        .into()
                    }
                };
                Layout::view(content, atlas.active_view.clone(), atlas.theme_mode)
            }
            AtlasState::Errored(e) => container(text(format!("Error: {e}")).size(16))
                .padding(40)
                .into(),
            AtlasState::Loading { .. } => {
                container(text("Loading...").size(16)).padding(40).into()
            }
        }
    }
}
