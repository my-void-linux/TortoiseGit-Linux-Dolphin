use crate::config::Config;
use crate::defaults::write_default_files;
use crate::migration::{load_config, save_config, validate_config, get_schema_string};
use crate::schema::get_schema_json;
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "togit-config")]
#[command(about = "Configuration management for togit.ai", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate config against schema
    Validate {
        /// Path to config file (default: ~/.config/togit.ai/config.json)
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Get a config value by key (dot notation)
    Get {
        /// Key to get (e.g., menuStyle, toolPaths.diff)
        key: String,
        /// Path to config file
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Set a config value by key
    Set {
        /// Key to set (e.g., menuStyle, toolPaths.diff)
        key: String,
        /// Value to set
        value: String,
        /// Path to config file
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Remove a toolPaths.<key> or actionCommands.<key> entry
    Remove {
        /// Key to remove (e.g., toolPaths.diff, actionCommands.revisiongraph)
        key: String,
        /// Path to config file
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Test a toolPaths.<key> entry (exists and is executable / found in PATH)
    Test {
        /// Key to test (e.g., toolPaths.diff)
        key: String,
        /// Path to config file
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Show current config as JSON
    Show {
        /// Path to config file
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Write default config and schema files
    Init {
        /// Force overwrite existing files
        #[arg(short, long)]
        force: bool,
    },
    /// Output schema as JSON
    Schema,
    /// List all menu groups and their actions
    Menus {
        /// Path to config file
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Move an action to a menu group
    Move {
        /// Action ID to move (e.g., revisiongraph, stash push)
        action: String,
        /// Target group name (e.g., Repository, Stash)
        group: String,
        /// Path to config file
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
    /// Remove an action from all groups (move to top level)
    Ungroup {
        /// Action ID to ungroup
        action: String,
        /// Path to config file
        #[arg(short, long)]
        config: Option<PathBuf>,
    },
}

pub fn run_cli() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Validate { config } => {
            let config_path = config.unwrap_or_else(|| {
                dirs::config_dir()
                    .map(|p| p.join("togit.ai/config.json"))
                    .unwrap_or_else(|| PathBuf::from("config.json"))
            });
            let content = std::fs::read_to_string(&config_path)?;
            let json: serde_json::Value = serde_json::from_str(&content)?;
            validate_config(&json)?;
            println!("Config is valid");
            Ok(())
        }
        Commands::Get { key, config } => {
            let config = load_config_from(config)?;
            let value = get_nested_value(&config, &key)?;
            println!("{}", value);
            Ok(())
        }
        Commands::Set { key, value, config } => {
            let mut config_obj = load_config_from(config)?;
            set_nested_value(&mut config_obj, &key, &value)?;
            save_config(&config_obj)?;
            println!("Set {} = {}", key, value);
            Ok(())
        }
        Commands::Remove { key, config } => {
            let mut config_obj = load_config_from(config)?;
            remove_nested_value(&mut config_obj, &key)?;
            save_config(&config_obj)?;
            println!("Removed {}", key);
            Ok(())
        }
        Commands::Test { key, config } => {
            let config_obj = load_config_from(config)?;
            test_tool_path(&config_obj, &key)
        }
        Commands::Show { config } => {
            let config = load_config_from(config)?;
            println!("{}", serde_json::to_string_pretty(&config)?);
            Ok(())
        }
        Commands::Init { force } => {
            let config_dir = dirs::config_dir()
                .map(|p| p.join("togit.ai"))
                .unwrap_or_else(|| PathBuf::from("."));
            let config_path = config_dir.join("config.json");
            let schema_path = config_dir.join("config.schema.json");

            if !force && (config_path.exists() || schema_path.exists()) {
                eprintln!("Config files already exist. Use --force to overwrite.");
                return Ok(());
            }

            write_default_files()?;
            println!("Default config and schema written to {}", config_dir.display());
            Ok(())
        }
        Commands::Schema => {
            println!("{}", get_schema_string());
            Ok(())
        }
        Commands::Menus { config } => {
            let config = load_config_from(config)?;
            for (group, actions) in &config.menus {
                println!("{}:", group);
                for action in actions {
                    println!("  - {}", action);
                }
            }
            Ok(())
        }
        Commands::Move { action, group, config } => {
            let mut config_obj = load_config_from(config)?;
            // Remove action from all groups first
            for (_, actions) in config_obj.menus.iter_mut() {
                actions.retain(|a| a != &action);
            }
            // Add to target group (create if needed)
            config_obj.menus.entry(group.clone()).or_insert_with(Vec::new).push(action.clone());
            save_config(&config_obj)?;
            println!("Moved '{}' to group '{}'", action, group);
            Ok(())
        }
        Commands::Ungroup { action, config } => {
            let mut config_obj = load_config_from(config)?;
            for (_, actions) in config_obj.menus.iter_mut() {
                actions.retain(|a| a != &action);
            }
            save_config(&config_obj)?;
            println!("Ungrouped '{}'", action);
            Ok(())
        }
    }
}

fn load_config_from(path: Option<PathBuf>) -> Result<Config> {
    if let Some(path) = path {
        let content = std::fs::read_to_string(&path)?;
        let mut json: serde_json::Value = serde_json::from_str(&content)?;
        crate::migration::migrate_config_version(&mut json)?;
        validate_config(&json)?;
        let mut config: Config = serde_json::from_value(json)?;
        config.tool_paths.ensure_defaults();
        Ok(config)
    } else {
        load_config()
    }
}

fn get_nested_value(config: &Config, key: &str) -> Result<String> {
    let json = serde_json::to_value(config)?;
    let parts: Vec<&str> = key.split('.').collect();
    let mut current = &json;
    for part in parts {
        current = current.get(part).ok_or_else(|| anyhow::anyhow!("Key not found: {}", key))?;
    }
    Ok(match current {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => "null".to_string(),
        _ => current.to_string(),
    })
}

fn set_nested_value(config: &mut Config, key: &str, value: &str) -> Result<()> {
    let parts: Vec<&str> = key.split('.').collect();
    match parts.as_slice() {
        ["menuStyle"] => {
            config.menu_style = match value.to_lowercase().as_str() {
                "flat" => crate::config::MenuStyle::Flat,
                "categorized" => crate::config::MenuStyle::Categorized,
                _ => return Err(anyhow::anyhow!("Invalid menu style: {}", value)),
            };
        }
        ["groupName"] => {
            if value.is_empty() || value.to_lowercase() == "null" {
                config.group_name = None;
            } else {
                config.group_name = Some(value.to_string());
            }
        }
        ["toolPaths", tool] => {
            config.tool_paths.set(tool, value);
        }
        ["actionVisibility", action] => {
            let visibility = value.parse::<bool>()?;
            match *action {
                "init" => config.action_visibility.init = visibility,
                "clone" => config.action_visibility.clone = visibility,
                "open" => config.action_visibility.open = visibility,
                "fetch" => config.action_visibility.fetch = visibility,
                "status" => config.action_visibility.status = visibility,
                "log" => config.action_visibility.log = visibility,
                "commit" => config.action_visibility.commit = visibility,
                "pull" => config.action_visibility.pull = visibility,
                "push" => config.action_visibility.push = visibility,
                "diff" => config.action_visibility.diff = visibility,
                "repostatus" => config.action_visibility.repostatus = visibility,
                "rebase" => config.action_visibility.rebase = visibility,
                "stashList" => config.action_visibility.stash_list = visibility,
                "stashPush" => config.action_visibility.stash_push = visibility,
                "stashPop" => config.action_visibility.stash_pop = visibility,
                "stashDrop" => config.action_visibility.stash_drop = visibility,
                "stashApply" => config.action_visibility.stash_apply = visibility,
                "branch" => config.action_visibility.branch = visibility,
                "merge" => config.action_visibility.merge = visibility,
                "cherrypick" => config.action_visibility.cherrypick = visibility,
                "gitignore" => config.action_visibility.gitignore = visibility,
                "remove" => config.action_visibility.remove = visibility,
                "config" => config.action_visibility.config = visibility,
                "revisiongraph" => config.action_visibility.revisiongraph = visibility,
                "about" => config.action_visibility.about = visibility,
                "settings" => config.action_visibility.settings = visibility,
                _ => return Err(anyhow::anyhow!("Unknown action: {}", action)),
            }
        }
        ["actionCommands", action] => {
            config.action_commands.insert(action.to_string(), value.to_string());
        }
        _ => return Err(anyhow::anyhow!("Unknown key: {}", key)),
    }
    Ok(())
}

fn remove_nested_value(config: &mut Config, key: &str) -> Result<()> {
    let parts: Vec<&str> = key.split('.').collect();
    match parts.as_slice() {
        ["toolPaths", tool] => {
            if config.tool_paths.remove(tool) {
                Ok(())
            } else {
                Err(anyhow::anyhow!("Key not found: {}", key))
            }
        }
        ["actionCommands", action] => {
            if config.action_commands.remove(*action).is_some() {
                Ok(())
            } else {
                Err(anyhow::anyhow!("Key not found: {}", key))
            }
        }
        _ => Err(anyhow::anyhow!("Unknown key: {}", key)),
    }
}

fn test_tool_path(config: &Config, key: &str) -> Result<()> {
    let parts: Vec<&str> = key.split('.').collect();
    let tool = match parts.as_slice() {
        ["toolPaths", tool] => *tool,
        _ => return Err(anyhow::anyhow!("test only supports toolPaths.<key>, got: {}", key)),
    };
    let value = config
        .tool_paths
        .get(tool)
        .ok_or_else(|| anyhow::anyhow!("{} not configured in toolPaths", key))?;
    let path = PathBuf::from(value);
    let ok = if value.contains('/') {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(&path)
            .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    } else {
        std::env::var_os("PATH")
            .map(|paths| {
                std::env::split_paths(&paths).any(|dir| {
                    let candidate = dir.join(value);
                    candidate.is_file()
                })
            })
            .unwrap_or(false)
    };
    if ok {
        println!("OK {} = {} (exists and executable/found in PATH)", key, value);
        Ok(())
    } else {
        Err(anyhow::anyhow!(
            "{} = {} does not exist, is not executable, or is not found in PATH",
            key,
            value
        ))
    }
}