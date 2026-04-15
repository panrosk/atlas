use std::{
    fs::{self, create_dir_all},
    path::{Path, PathBuf},
};

use crate::config::domain::{BooksConfig, Config, Preferences, Storage};

pub async fn initialize_configuration_env<P: AsRef<Path>>(root_path: Option<P>) -> Config {
    let base_dir_path = get_base_directory_path(&root_path);
    let base_config_path: PathBuf = get_base_config_path(&root_path);

    create_dir_all(&base_dir_path)
        .expect("Failed to created atlas dir which is where youre files will be stored");
    create_dir_all(&base_config_path)
        .expect("Failed to create .atlas which is were configuration is");

    let bookmarks_dir = base_dir_path.join("bookmarks");
    let highlights_dir = base_dir_path.join("highlights");
    let books_path = base_dir_path.join("books");
    let raw_sources_dir = base_dir_path.join("raw_sources");
    let plugins_dir = base_dir_path.join("plugins");
    let covers_dir = base_dir_path.join("covers");
    let feeds_path = base_dir_path.join("feeds");

    let db_path = base_dir_path.join("atlas.db");

    for path in [
        &highlights_dir,
        &bookmarks_dir,
        &books_path,
        &raw_sources_dir,
        &plugins_dir,
        &covers_dir,
        &feeds_path,
    ] {
        create_dir_all(path).expect("Failed to create data subdirectory");
    }

    // Create SQLite database and run migrations
    let db_path_str = db_path.to_str().expect("Invalid database path");
    let pool = crate::db::get_pool(db_path_str)
        .await
        .expect("Failed to create database and run migrations");

    // Close the pool since we only needed it for initialization
    pool.close().await;

    let books_config = BooksConfig {
        books_dir: books_path.clone(),
        covers_dir: covers_dir.clone(),
        auto_tags: vec!["imported".to_string()],
        watch: Default::default(),
    };

    let storage = Storage {
        bookmarks_dir,
        highlights_dir,
        books_path,
        raw_sources_dir,
        db_path,
        plugins_dir,
        feeds_path,
    };

    let preferences = Preferences {
        language: "en".to_string(),
        theme: "light".to_string(),
        default_editor: "nano".to_string(),
        export_format: "json".to_string(),
    };

    let config = Config {
        storage,
        preferences,
        sync: None,
        advanced: None,
        books: books_config,
    };

    let path_for_config = base_config_path.join("config.yaml");
    let yaml = serde_yml::to_string(&config).expect("Failed to serialized configuration yaml");
    fs::write(&path_for_config, &yaml).expect("Error trying to write to yaml config");

    config
}

pub fn get_base_config_path<P: AsRef<Path>>(custom_path: &Option<P>) -> PathBuf {
    match custom_path {
        Some(p) => p.as_ref().join(".atlas"),
        None => home::home_dir()
            .expect("No se pudo obtener el HOME del usuario")
            .join(".atlas"),
    }
}

pub fn get_base_directory_path<P: AsRef<Path>>(custom_path: &Option<P>) -> PathBuf {
    let base_path = match custom_path {
        Some(p) => {
            let path = p.as_ref();
            if !path.is_absolute() {
                panic!("Custom path must be an absolute path: {:?}", path);
            }
            path.to_path_buf()
        }
        None => {
            let home = home::home_dir().expect("No se pudo obtener el HOME del usuario");
            home.join("atlas")
        }
    };

    base_path
}

pub fn is_configuration_setup() -> bool {
    let config_dir = get_base_config_path(&None::<&Path>);
    let config_file = config_dir.join("config.yaml");

    config_dir.is_dir() && config_file.is_file()
}

pub fn mark_setup_complete<P: AsRef<Path>>(custom_path: &Option<P>) {
    let config_dir = get_base_config_path(custom_path);
    let setup_flag_file = config_dir.join(".setup_complete");

    fs::write(&setup_flag_file, "").expect("Failed to create setup completion flag");
}

pub fn is_setup_complete() -> bool {
    let config_dir = get_base_config_path(&None::<&Path>);
    let setup_flag_file = config_dir.join(".setup_complete");

    setup_flag_file.is_file()
}

pub fn is_setup_complete_with_path<P: AsRef<Path>>(custom_path: &Option<P>) -> bool {
    let config_dir = get_base_config_path(custom_path);
    let setup_flag_file = config_dir.join(".setup_complete");

    setup_flag_file.is_file()
}

pub async fn load_configuration<P: AsRef<Path>>(root_path: Option<P>) -> Config {
    if let Some(root_path) = root_path {
        // Create the root directory if it doesn't exist
        if !root_path.as_ref().exists() {
            create_dir_all(root_path.as_ref()).expect("Failed to create root directory");
        }

        if !root_path.as_ref().is_dir() {
            panic!(
                "❌ The root path must be a directory: {:?}",
                root_path.as_ref()
            );
        }

        let config_dir = root_path.as_ref().join(".atlas");
        let config_file = config_dir.join("config.yaml");

        if !config_dir.is_dir() || !config_file.is_file() {
            return initialize_configuration_env(Some(root_path)).await;
        }

        let configuration = fs::read_to_string(config_file).expect("Error reading config file");
        let config: Config =
            serde_yml::from_str(&configuration).expect("Error parsing config file");

        config
    } else {
        initialize_configuration_env(None::<&Path>).await
    }
}
