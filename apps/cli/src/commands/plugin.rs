use crate::commands::{AppCommand, AppContext};
use anyhow::Result;
use clap::{ArgMatches, Command};
use plugins::{AtlasRuntime, PluginLoader};

pub struct Plugin;

#[async_trait::async_trait]
impl AppCommand for Plugin {
    fn command() -> Command {
        Command::new("plugin")
            .about("Execute plugins")
            .subcommand(Command::new("list").about("List all available plugins"))
            .arg(
                clap::Arg::new("plugin")
                    .help("Plugin name (e.g., 'openlibrary')")
                    .index(1),
            )
            .arg(
                clap::Arg::new("function")
                    .help("Function to call (e.g., 'fetch_by_isbn')")
                    .index(2),
            )
            .arg(
                clap::Arg::new("args")
                    .help("Arguments for the function")
                    .num_args(0..)
                    .index(3),
            )
            .arg_required_else_help(true)
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        match matches.subcommand() {
            Some(("list", _)) => {
                if let Err(e) = Self::list_plugins(&ctx).await {
                    eprintln!("Error listing plugins: {}", e);
                }
            }
            _ => {
                if let Err(e) = Self::execute_plugin(ctx, matches).await {
                    eprintln!("Error executing plugin: {}", e);
                }
            }
        }
    }
}

impl Plugin {
    async fn list_plugins(ctx: &AppContext) -> Result<()> {
        let mut loader = PluginLoader::new(ctx._config.storage.plugins_dir.clone());
        loader.scan().map_err(|e| anyhow::anyhow!("{}", e))?;

        let plugins = loader.list_plugins();

        if plugins.is_empty() {
            println!(
                "No plugins found in: {}",
                ctx._config.storage.plugins_dir.display()
            );
            return Ok(());
        }

        println!("\nAvailable Plugins:");
        println!("{}", "=".repeat(60));

        for plugin_info in plugins {
            let manifest = &plugin_info.manifest;
            println!("\nPlugin: {}", manifest.name);
            println!("  ID: {}", manifest.id);
            println!("  Version: {}", manifest.version);
            println!("  Description: {}", manifest.description);
            println!("  Author: {}", manifest.author);

            if let Some(functions) = &manifest.functions {
                println!("  Functions:");
                for func in functions {
                    print!("    - {}", func.name);
                    if let Some(args) = &func.args {
                        let arg_names: Vec<String> = args.iter().map(|a| a.name.clone()).collect();
                        print!(" <{}>", arg_names.join("> <"));
                    }
                    println!(" - {}", func.description);
                }
            }
        }

        println!("\n{}", "=".repeat(60));
        println!("\nUsage: atlas plugin <plugin-name> <function-name> <args...>");
        println!("Example: atlas plugin openlibrary fetch_by_isbn 9780132350884\n");

        Ok(())
    }

    async fn execute_plugin(ctx: AppContext, matches: &ArgMatches) -> Result<()> {
        let plugin_name = matches
            .get_one::<String>("plugin")
            .ok_or_else(|| anyhow::anyhow!("Plugin name is required"))?;

        let function_name = matches
            .get_one::<String>("function")
            .ok_or_else(|| anyhow::anyhow!("Function name is required"))?;

        let args: Vec<String> = matches
            .get_many::<String>("args")
            .map(|vals| vals.map(|s| s.to_string()).collect())
            .unwrap_or_default();

        println!("Executing plugin: {}", plugin_name);
        println!("Function: {}", function_name);
        if !args.is_empty() {
            println!("Arguments: {}", args.join(", "));
        }
        println!();

        let mut loader = PluginLoader::new(ctx._config.storage.plugins_dir.clone());
        loader.scan().map_err(|e| anyhow::anyhow!("{}", e))?;

        let plugin_info = loader
            .get_plugin(plugin_name)
            .ok_or_else(|| anyhow::anyhow!("Plugin '{}' not found", plugin_name))?;

        let lua_code = std::fs::read_to_string(&plugin_info.lua_file)?;
        let function_call = Self::build_function_call(plugin_name, function_name, &args);
        let book_service = ctx.book_service.clone();
        let plugins_dir = ctx._config.storage.plugins_dir.clone();

        // Execute in a blocking task with local runtime since Lua runtime is not Send
        tokio::task::spawn_blocking(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async move {
                let runtime = AtlasRuntime::with_database_and_plugins(book_service, plugins_dir)
                    .map_err(|e| anyhow::anyhow!("{}", e))?;
                runtime
                    .execute_async(&lua_code)
                    .await
                    .map_err(|e| anyhow::anyhow!("{}", e))?;
                runtime
                    .execute_async(&function_call)
                    .await
                    .map_err(|e| anyhow::anyhow!("{}", e))?;
                Ok::<(), anyhow::Error>(())
            })
        })
        .await??;

        Ok(())
    }

    fn build_function_call(plugin_name: &str, function_name: &str, args: &[String]) -> String {
        let lua_args: Vec<String> = args.iter().map(|arg| format!("'{}'", arg)).collect();

        let args_str = lua_args.join(", ");

        format!(
            r#"
            local plugin = require('{}')
            if plugin and plugin.{} then
                local result, err = plugin.{}({})
                if err then
                    print('Error: ' .. err)
                end
            else
                print('Function {} not found in plugin {}')
            end
            "#,
            plugin_name, function_name, function_name, args_str, function_name, plugin_name
        )
    }
}
