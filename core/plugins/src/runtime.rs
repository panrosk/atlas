use crate::{PluginError, Result};
use books::{BookRepository, BookService, FileRepository};
use mlua::{Lua, LuaOptions, StdLib};
use std::path::PathBuf;
use std::sync::Arc;

/// The Atlas Lua Runtime - a sandboxed Lua environment with bundled libraries
pub struct AtlasRuntime {
    lua: Lua,
    plugins_dir: Option<PathBuf>,
}

impl AtlasRuntime {
    /// Create a new Atlas Lua runtime with sandboxing and bundled libraries
    pub fn new() -> Result<Self> {
        let lua = Lua::new_with(
            StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::OS,
            LuaOptions::default(),
        )?;

        let runtime = Self {
            lua,
            plugins_dir: None,
        };

        runtime.load_stdlib()?;
        runtime.sandbox()?;
        crate::api::expose_http_api(&runtime.lua)?;
        runtime.expose_custom_require()?;

        Ok(runtime)
    }

    /// Create a new Atlas Lua runtime with database support
    pub fn with_database<R, F>(service: Arc<BookService<R, F>>) -> Result<Self>
    where
        R: BookRepository + 'static,
        F: FileRepository + 'static,
    {
        let lua = Lua::new_with(
            StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::OS,
            LuaOptions::default(),
        )?;

        let runtime = Self {
            lua,
            plugins_dir: None,
        };

        runtime.load_stdlib()?;
        runtime.sandbox()?;
        crate::api::expose_http_api(&runtime.lua)?;
        crate::api::expose_database_api(&runtime.lua, service)?;
        runtime.expose_custom_require()?;

        Ok(runtime)
    }

    /// Create a new Atlas Lua runtime with database and custom plugins directory
    pub fn with_database_and_plugins<R, F>(
        service: Arc<BookService<R, F>>,
        plugins_dir: PathBuf,
    ) -> Result<Self>
    where
        R: BookRepository + 'static,
        F: FileRepository + 'static,
    {
        let lua = Lua::new_with(
            StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::OS,
            LuaOptions::default(),
        )?;

        let runtime = Self {
            lua,
            plugins_dir: Some(plugins_dir),
        };

        runtime.load_stdlib()?;
        runtime.sandbox()?;
        crate::api::expose_http_api(&runtime.lua)?;
        crate::api::expose_database_api(&runtime.lua, service)?;
        runtime.expose_custom_require()?;

        Ok(runtime)
    }

    /// Load bundled Lua standard library
    fn load_stdlib(&self) -> Result<()> {
        // Expose proper JSON decode using Rust serde_json
        let json_decode = self.lua.create_function(|lua, json_str: String| {
            let value: serde_json::Value = serde_json::from_str(&json_str)
                .map_err(|e| mlua::Error::external(format!("JSON parse error: {}", e)))?;

            json_value_to_lua(&lua, &value)
        })?;

        let json_encode = self.lua.create_function(|_lua, _value: mlua::Value| {
            // Simple placeholder for now
            Ok("{}".to_string())
        })?;

        let json_module = self.lua.create_table()?;
        json_module.set("decode", json_decode)?;
        json_module.set("encode", json_encode)?;
        self.lua.globals().set("json", json_module)?;

        Ok(())
    }

    /// Expose custom require() for loading Lua modules/plugins
    fn expose_custom_require(&self) -> Result<()> {
        let plugins_dir = self.plugins_dir.clone();

        let require_fn = self.lua.create_function(move |lua, module_name: String| {
            println!("[REQUIRE] Loading module: {}", module_name);

            let plugin_path = if let Some(ref dir) = plugins_dir {
                let init_path = dir.join(&module_name).join("init.lua");
                if init_path.exists() {
                    println!("[REQUIRE] Using plugin directory: {}", init_path.display());
                    init_path
                } else {
                    let direct_path = dir.join(format!("{}.lua", module_name));
                    println!("[REQUIRE] Using direct file: {}", direct_path.display());
                    direct_path
                }
            } else {
                let manifest_dir = env!("CARGO_MANIFEST_DIR");
                let path = PathBuf::from(format!("{}/examples/{}.lua", manifest_dir, module_name));
                println!("[REQUIRE] Using fallback examples directory: {}", path.display());
                path
            };

            let code = std::fs::read_to_string(&plugin_path)
                .map_err(|e| mlua::Error::external(format!("Module '{}' not found at {}: {}", module_name, plugin_path.display(), e)))?;

            println!("[REQUIRE] Module loaded, executing...");
            let result: mlua::Value = lua.load(&code).set_name(&module_name).eval()?;

            // Validate that the plugin has a help() method
            if let mlua::Value::Table(ref plugin_table) = result {
                match plugin_table.get::<mlua::Function>("help") {
                    Ok(_) => {
                        println!("[REQUIRE] ✓ Plugin has help() method");
                    }
                    Err(_) => {
                        return Err(mlua::Error::external(format!(
                            "Plugin '{}' must provide a help() method. All plugins are required to be self-documenting.\n\
                             Example:\n\
                             function {}.help()\n  \
                               return {{\n    \
                                 name = \"{}\",\n    \
                                 description = \"...\",\n    \
                                 functions = {{ ... }}\n  \
                               }}\n\
                             end",
                            module_name, module_name, module_name
                        )));
                    }
                }
            } else {
                return Err(mlua::Error::external(format!(
                    "Plugin '{}' must return a table with a help() method",
                    module_name
                )));
            }

            Ok(result)
        })?;

        self.lua.globals().set("require", require_fn)?;
        println!("[RUNTIME] Custom require() function exposed");

        Ok(())
    }

    /// Apply sandboxing - remove dangerous functions
    fn sandbox(&self) -> Result<()> {
        self.lua
            .load(
                r#"
            loadfile = nil
            dofile = nil
            require = nil

            if os then
                os.execute = nil
                os.remove = nil
                os.rename = nil
                os.exit = nil
                os.setlocale = nil
                os.tmpname = nil
            end

            io = nil
            debug = nil
        "#,
            )
            .exec()?;

        Ok(())
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    pub fn execute(&self, code: &str) -> Result<()> {
        self.lua.load(code).exec()?;
        Ok(())
    }

    pub async fn execute_async(&self, code: &str) -> Result<()> {
        self.lua.load(code).exec_async().await?;
        Ok(())
    }

    pub fn eval<T>(&self, code: &str) -> Result<T>
    where
        T: mlua::FromLua,
    {
        let result = self.lua.load(code).eval()?;
        Ok(result)
    }

    pub async fn call_function<A, R>(&self, name: &str, args: A) -> Result<R>
    where
        A: mlua::IntoLuaMulti,
        R: mlua::FromLuaMulti,
    {
        let func: mlua::Function = self
            .lua
            .globals()
            .get(name)
            .map_err(|_| PluginError::PluginNotFound(name.to_string()))?;

        let result = func.call_async(args).await?;
        Ok(result)
    }
}

/// Helper function to convert serde_json::Value to Lua values
fn json_value_to_lua(lua: &Lua, value: &serde_json::Value) -> mlua::Result<mlua::Value> {
    use serde_json::Value;

    match value {
        Value::Null => Ok(mlua::Value::Nil),
        Value::Bool(b) => Ok(mlua::Value::Boolean(*b)),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(mlua::Value::Integer(i))
            } else if let Some(f) = n.as_f64() {
                Ok(mlua::Value::Number(f))
            } else {
                Ok(mlua::Value::Nil)
            }
        }
        Value::String(s) => Ok(mlua::Value::String(lua.create_string(s)?)),
        Value::Array(arr) => {
            let table = lua.create_table()?;
            for (i, item) in arr.iter().enumerate() {
                table.set(i + 1, json_value_to_lua(lua, item)?)?;
            }
            Ok(mlua::Value::Table(table))
        }
        Value::Object(obj) => {
            let table = lua.create_table()?;
            for (key, val) in obj {
                table.set(key.as_str(), json_value_to_lua(lua, val)?)?;
            }
            Ok(mlua::Value::Table(table))
        }
    }
}
