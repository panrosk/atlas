use crate::error::Result;
use books::domain::book::{Book, ReadStatus};
use books::services::book::UpdateBookInput;
use books::{BookRepository, BookService, FileRepository};
use mlua::{Lua, Table, Value};
use std::sync::Arc;

/// Exposes database operations to Lua plugins using Arc<BookService>
/// Following the same pattern as the CLI (AppContext)  
pub fn expose_database_api<R, F>(lua: &Lua, service: Arc<BookService<R, F>>) -> Result<()>
where
    R: BookRepository + 'static,
    F: FileRepository + 'static,
{
    println!("[DATABASE API] Exposing book operations via BookService...");

    let book_module = lua.create_table()?;

    // book.get_by_isbn(isbn) -> table or nil
    let svc = Arc::clone(&service);
    let get_by_isbn = lua.create_async_function(move |lua, isbn: String| {
        let service = Arc::clone(&svc);
        async move {
            println!("[DATABASE] Getting book by ISBN: {}", isbn);
            match service.find_by_isbn(&isbn).await {
                Ok(Some(book)) => {
                    println!("[DATABASE] Book found: {}", book.title);
                    Ok(Value::Table(book_to_lua_table(&lua, &book)?))
                }
                Ok(None) => {
                    println!("[DATABASE] Book not found for ISBN: {}", isbn);
                    Ok(Value::Nil)
                }
                Err(e) => Err(mlua::Error::external(format!("Database error: {}", e))),
            }
        }
    })?;

    // book.search(query) -> array of books
    let svc = Arc::clone(&service);
    let search = lua.create_async_function(move |lua, query: String| {
        let service = Arc::clone(&svc);
        async move {
            println!("[DATABASE] Searching for: {}", query);
            let books = service
                .search_books(&query)
                .await
                .map_err(|e| mlua::Error::external(format!("Search error: {}", e)))?;

            let results = lua.create_table()?;
            for (i, book) in books.iter().enumerate() {
                results.set(i + 1, book_to_lua_table(&lua, book)?)?;
            }

            println!("[DATABASE] Found {} books", books.len());
            Ok(results)
        }
    })?;

    // book.list_all() -> array of books
    let svc = Arc::clone(&service);
    let list_all = lua.create_async_function(move |lua, _: ()| {
        let service = Arc::clone(&svc);
        async move {
            println!("[DATABASE] Listing all books...");
            let options = books::services::book::ListBooksOptions::default();
            let books = service
                .list_books(options)
                .await
                .map_err(|e| mlua::Error::external(format!("Database error: {}", e)))?;

            let results = lua.create_table()?;
            for (i, book) in books.iter().enumerate() {
                results.set(i + 1, book_to_lua_table(&lua, book)?)?;
            }

            println!("[DATABASE] Found {} books", books.len());
            Ok(results)
        }
    })?;

    // book.add_tag(book_id, tag) -> success
    let svc = Arc::clone(&service);
    let add_tag = lua.create_async_function(move |_lua, (book_id, tag): (String, String)| {
        let service = Arc::clone(&svc);
        async move {
            println!("[DATABASE] Adding tag '{}' to book {}", tag, book_id);
            let id = uuid::Uuid::parse_str(&book_id)
                .map_err(|e| mlua::Error::external(format!("Invalid UUID: {}", e)))?;

            service
                .add_tag(id, tag)
                .await
                .map_err(|e| mlua::Error::external(format!("Failed to add tag: {}", e)))?;

            println!("[DATABASE] ✓ Tag added");
            Ok(true)
        }
    })?;

    // book.remove_tag(book_id, tag) -> success
    let svc = Arc::clone(&service);
    let remove_tag = lua.create_async_function(move |_lua, (book_id, tag): (String, String)| {
        let service = Arc::clone(&svc);
        async move {
            println!("[DATABASE] Removing tag '{}' from book {}", tag, book_id);
            let id = uuid::Uuid::parse_str(&book_id)
                .map_err(|e| mlua::Error::external(format!("Invalid UUID: {}", e)))?;

            service
                .remove_tag(id, tag)
                .await
                .map_err(|e| mlua::Error::external(format!("Failed to remove tag: {}", e)))?;

            println!("[DATABASE] ✓ Tag removed");
            Ok(true)
        }
    })?;

    // book.list_all_tags() -> array of tags
    let svc = Arc::clone(&service);
    let list_all_tags = lua.create_async_function(move |lua, _: ()| {
        let service = Arc::clone(&svc);
        async move {
            println!("[DATABASE] Listing all tags...");
            let tags = service
                .list_all_tags()
                .await
                .map_err(|e| mlua::Error::external(format!("Database error: {}", e)))?;

            let result = lua.create_table()?;
            for (i, tag) in tags.iter().enumerate() {
                result.set(i + 1, tag.clone())?;
            }

            println!("[DATABASE] Found {} unique tags", tags.len());
            Ok(result)
        }
    })?;

    // book.update_status(book_id, status) -> success
    let svc = Arc::clone(&service);
    let update_status =
        lua.create_async_function(move |_lua, (book_id, status): (String, String)| {
            let service = Arc::clone(&svc);
            async move {
                println!(
                    "[DATABASE] Updating read status for book {}: {}",
                    book_id, status
                );
                let id = uuid::Uuid::parse_str(&book_id)
                    .map_err(|e| mlua::Error::external(format!("Invalid UUID: {}", e)))?;

                let read_status = match status.as_str() {
                    "ToRead" => ReadStatus::ToRead,
                    "Reading" => ReadStatus::Reading,
                    "Finished" => ReadStatus::Finished,
                    "Abandoned" => ReadStatus::Abandoned,
                    "Reference" => ReadStatus::Reference,
                    _ => return Err(mlua::Error::external(format!("Invalid status: {}", status))),
                };

                service.update_status(id, read_status).await.map_err(|e| {
                    mlua::Error::external(format!("Failed to update status: {}", e))
                })?;

                println!("[DATABASE] ✓ Status updated");
                Ok(true)
            }
        })?;

    // book.get_stats() -> stats table
    let svc = Arc::clone(&service);
    let get_stats = lua.create_async_function(move |lua, _: ()| {
        let service = Arc::clone(&svc);
        async move {
            println!("[DATABASE] Getting library statistics...");
            let stats = service
                .get_library_stats()
                .await
                .map_err(|e| mlua::Error::external(format!("Failed to get stats: {}", e)))?;

            let result = lua.create_table()?;
            result.set("total_books", stats.total_books)?;
            result.set("books_to_read", stats.books_to_read)?;
            result.set("books_reading", stats.books_reading)?;
            result.set("books_finished", stats.books_finished)?;
            result.set("books_abandoned", stats.books_abandoned)?;
            result.set("books_reference", stats.books_reference)?;
            result.set("total_tags", stats.total_tags as i64)?;
            result.set("uncategorized_books", stats.uncategorized_books as i64)?;

            println!("[DATABASE] ✓ Statistics retrieved");
            Ok(result)
        }
    })?;

    // book.update_cover(isbn, cover_path, cover_url) -> success
    let svc = Arc::clone(&service);
    let update_cover = lua.create_async_function(
        move |_lua, (isbn, cover_path, cover_url): (String, String, String)| {
            let service = Arc::clone(&svc);
            async move {
                println!("[DATABASE] Updating cover for ISBN: {}", isbn);

                // Find the book by ISBN
                let book = match service.find_by_isbn(&isbn).await {
                    Ok(Some(book)) => book,
                    Ok(None) => {
                        return Err(mlua::Error::external(format!(
                            "Book not found with ISBN: {}",
                            isbn
                        )));
                    }
                    Err(e) => return Err(mlua::Error::external(format!("Database error: {}", e))),
                };

                // Create updated metadata with new cover fields
                let mut updated_metadata = book.metadata.clone();
                updated_metadata.cover_path = Some(std::path::PathBuf::from(&cover_path));
                updated_metadata.cover_url = Some(cover_url);

                // Create update input
                let input = UpdateBookInput {
                    metadata: Some(updated_metadata),
                    ..Default::default()
                };

                // Update the book
                service
                    .update_book(book.id, input)
                    .await
                    .map_err(|e| mlua::Error::external(format!("Failed to update book: {}", e)))?;

                println!("[DATABASE] ✓ Cover updated for ISBN: {}", isbn);
                Ok(true)
            }
        },
    )?;

    // book.update(book_id, updates_table) -> success
    // Generic update function that accepts a table of fields to update
    let svc = Arc::clone(&service);
    let update_book =
        lua.create_async_function(move |_lua, (book_id, updates): (String, Table)| {
            let service = Arc::clone(&svc);
            async move {
                println!("[DATABASE] Updating book: {}", book_id);

                let id = uuid::Uuid::parse_str(&book_id)
                    .map_err(|e| mlua::Error::external(format!("Invalid UUID: {}", e)))?;

                // Build UpdateBookInput from the Lua table
                let mut input = UpdateBookInput::default();

                // Check for ISBN update
                if let Ok(isbn) = updates.get::<String>("isbn") {
                    println!("[DATABASE]   Setting ISBN: {}", isbn);
                    input.isbn = Some(isbn);
                }

                // Check for title update
                if let Ok(title) = updates.get::<String>("title") {
                    println!("[DATABASE]   Setting title: {}", title);
                    input.title = Some(title);
                }

                // Check for author update
                if let Ok(author) = updates.get::<String>("author") {
                    println!("[DATABASE]   Setting author: {}", author);
                    input.author = Some(author);
                }

                // Check for metadata updates (cover_path, cover_url)
                let has_cover_path = updates.contains_key("cover_path")?;
                let has_cover_url = updates.contains_key("cover_url")?;

                if has_cover_path || has_cover_url {
                    // Get the current book to merge metadata
                    let book = service
                        .get_book_or_fail(id)
                        .await
                        .map_err(|e| mlua::Error::external(format!("Book not found: {}", e)))?;

                    let mut updated_metadata = book.metadata.clone();

                    if has_cover_path {
                        if let Ok(cover_path) = updates.get::<String>("cover_path") {
                            println!("[DATABASE]   Setting cover_path: {}", cover_path);
                            updated_metadata.cover_path =
                                Some(std::path::PathBuf::from(cover_path));
                        }
                    }

                    if has_cover_url {
                        if let Ok(cover_url) = updates.get::<String>("cover_url") {
                            println!("[DATABASE]   Setting cover_url: {}", cover_url);
                            updated_metadata.cover_url = Some(cover_url);
                        }
                    }

                    input.metadata = Some(updated_metadata);
                }

                // Update the book
                service
                    .update_book(id, input)
                    .await
                    .map_err(|e| mlua::Error::external(format!("Failed to update book: {}", e)))?;

                println!("[DATABASE] ✓ Book updated");
                Ok(true)
            }
        })?;

    book_module.set("get_by_isbn", get_by_isbn)?;
    book_module.set("search", search)?;
    book_module.set("list_all", list_all)?;
    book_module.set("add_tag", add_tag)?;
    book_module.set("remove_tag", remove_tag)?;
    book_module.set("list_all_tags", list_all_tags)?;
    book_module.set("update_status", update_status)?;
    book_module.set("get_stats", get_stats)?;
    book_module.set("update_cover", update_cover)?;
    book_module.set("update", update_book)?;

    lua.globals().set("book", book_module)?;
    println!("[DATABASE API] ✓ Exposed 10 book operations");
    Ok(())
}

/// Helper function to convert a Book to a Lua table
fn book_to_lua_table(lua: &Lua, book: &Book) -> mlua::Result<Table> {
    let result = lua.create_table()?;

    result.set("id", book.id.to_string())?;
    result.set("title", book.title.clone())?;

    if let Some(ref author) = book.author {
        result.set("author", author.clone())?;
    }
    if let Some(ref isbn) = book.isbn {
        result.set("isbn", isbn.clone())?;
    }

    // Metadata
    if let Some(ref cover_url) = book.metadata.cover_url {
        result.set("cover_url", cover_url.clone())?;
    }
    if let Some(ref cover_path) = book.metadata.cover_path {
        result.set("cover_path", cover_path.to_string_lossy().to_string())?;
    }
    if let Some(ref publisher) = book.metadata.publisher {
        result.set("publisher", publisher.clone())?;
    }
    if let Some(ref description) = book.metadata.description {
        result.set("description", description.clone())?;
    }
    if let Some(page_count) = book.metadata.page_count {
        result.set("page_count", page_count as i64)?;
    }

    // Tags
    let tags_table = lua.create_table()?;
    for (i, tag) in book.tags.iter().enumerate() {
        tags_table.set(i + 1, tag.clone())?;
    }
    result.set("tags", tags_table)?;

    // Read status
    let status_str = match book.read_status {
        ReadStatus::ToRead => "ToRead",
        ReadStatus::Reading => "Reading",
        ReadStatus::Finished => "Finished",
        ReadStatus::Abandoned => "Abandoned",
        ReadStatus::Reference => "Reference",
    };
    result.set("read_status", status_str)?;

    // Dates
    result.set("added_date", book.added_date.to_rfc3339())?;
    result.set("modified_date", book.modified_date.to_rfc3339())?;

    Ok(result)
}
