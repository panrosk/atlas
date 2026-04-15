use crate::manifest::PluginManifest;
use crate::{PluginError, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct PluginInfo {
    pub manifest: PluginManifest,
    pub plugin_dir: PathBuf,
    pub lua_file: PathBuf,
}

pub struct PluginLoader {
    plugins_dir: PathBuf,
    discovered_plugins: HashMap<String, PluginInfo>,
}

impl PluginLoader {
    pub fn new(plugins_dir: PathBuf) -> Self {
        Self {
            plugins_dir,
            discovered_plugins: HashMap::new(),
        }
    }

    pub fn scan(&mut self) -> Result<()> {
        println!(
            "[PLUGIN LOADER] Scanning plugins directory: {}",
            self.plugins_dir.display()
        );

        if !self.plugins_dir.exists() {
            return Err(PluginError::PluginNotFound(format!(
                "Plugins directory not found: {}",
                self.plugins_dir.display()
            )));
        }

        let entries = std::fs::read_dir(&self.plugins_dir).map_err(|e| {
            PluginError::LoadError(format!("Failed to read plugins directory: {}", e))
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| PluginError::LoadError(e.to_string()))?;
            let path = entry.path();

            if path.is_dir() {
                if let Err(e) = self.load_plugin(&path) {
                    eprintln!(
                        "[PLUGIN LOADER] Warning: Failed to load plugin from {}: {}",
                        path.display(),
                        e
                    );
                }
            }
        }

        println!(
            "[PLUGIN LOADER] Found {} plugins",
            self.discovered_plugins.len()
        );
        Ok(())
    }

    fn load_plugin(&mut self, plugin_dir: &Path) -> Result<()> {
        let manifest_path = plugin_dir.join("plugin.json");
        let lua_path = plugin_dir.join("init.lua");

        if !manifest_path.exists() {
            return Err(PluginError::LoadError(format!(
                "plugin.json not found in {}",
                plugin_dir.display()
            )));
        }

        if !lua_path.exists() {
            return Err(PluginError::LoadError(format!(
                "init.lua not found in {}",
                plugin_dir.display()
            )));
        }

        let manifest = PluginManifest::load_from_file(&manifest_path)
            .map_err(|e| PluginError::LoadError(format!("Failed to parse plugin.json: {}", e)))?;

        let plugin_info = PluginInfo {
            manifest: manifest.clone(),
            plugin_dir: plugin_dir.to_path_buf(),
            lua_file: lua_path,
        };

        println!(
            "[PLUGIN LOADER] Loaded plugin: {} ({})",
            manifest.name, manifest.id
        );
        self.discovered_plugins
            .insert(manifest.id.clone(), plugin_info);

        Ok(())
    }

    pub fn get_plugin(&self, plugin_id: &str) -> Option<&PluginInfo> {
        self.discovered_plugins.get(plugin_id)
    }

    pub fn list_plugins(&self) -> Vec<&PluginInfo> {
        self.discovered_plugins.values().collect()
    }

    pub fn has_plugin(&self, plugin_id: &str) -> bool {
        self.discovered_plugins.contains_key(plugin_id)
    }
}
