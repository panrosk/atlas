use crate::Result;
use books::{BookRepository, BookService, FileRepository};
use mlua::Lua;
use std::sync::Arc;

pub mod database;
pub mod http;

/// Expose HTTP API to Lua
pub fn expose_http_api(lua: &Lua) -> Result<()> {
    http::expose_http_api(lua)?;
    Ok(())
}

/// Expose Database API to Lua using Arc<BookService>
pub fn expose_database_api<R, F>(lua: &Lua, service: Arc<BookService<R, F>>) -> Result<()>
where
    R: BookRepository + 'static,
    F: FileRepository + 'static,
{
    database::expose_database_api(lua, service)?;
    Ok(())
}
