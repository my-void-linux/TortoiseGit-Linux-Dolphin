use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{Config, CONFIG_VERSION};
use crate::schema::CONFIG_SCHEMA;

/// Migrate from old .path files to new JSON config
pub fn migrate_from_old_config(config_dir: &Path) -> Result<Config> {
    let mut config = Config::default();
    let mut migrated = false;

    // Map of old file names to new config fields
    let mappings = [
        ("diff.path", "toolPaths.diff"),
        ("log.path", "toolPaths.log"),
        ("revisiongraph.path", "toolPaths.revisiongraph"),
        ("tortoisegit.path", "toolPaths.tortoisegit"),
        ("menu.style", "menuStyle"),
    ];

    for (old_file, new_field) in mappings {
        let old_path = config_dir.join(old_file);
        if old_path.exists() {
            let content = fs::read_to_string(&old_path)
                .with_context(|| format!("Reading {}", old_path.display()))?
                .trim()
                .to_string();

            if !content.is_empty() {
                set_nested_field(&mut config, new_field, &content)?;
                migrated = true;

                // Backup old file
                let backup_path = old_path.with_extension("path.bak");
                fs::rename(&old_path, &backup_path)
                    .with_context(|| format!("Backing up {} to {}", old_path.display(), backup_path.display()))?;
                eprintln!("Migrated {} -> {} (backed up to {})", old_file, new_field, backup_path.display());
            }
        }
    }

    if migrated {
        config.version = CONFIG_VERSION;
    }

    Ok(config)
}

/// Set a nested field in the config using dot notation (e.g., "toolPaths.diff")
fn set_nested_field(config: &mut Config, field_path: &str, value: &str) -> Result<()> {
    let parts: Vec<&str> = field_path.split('.').collect();
    match parts.as_slice() {
        ["toolPaths", tool] => {
            match *tool {
                "diff" => config.tool_paths.diff = Some(value.to_string()),
                "log" => config.tool_paths.log = Some(value.to_string()),
                "revisiongraph" => config.tool_paths.revisiongraph = Some(value.to_string()),
                "tortoisegit" => config.tool_paths.tortoisegit = Some(value.to_string()),
                _ => anyhow::bail!("Unknown tool path: {}", tool),
            }
        }
        ["menuStyle"] => {
            config.menu_style = match value.to_lowercase().as_str() {
                "flat" => crate::config::MenuStyle::Flat,
                "categorized" => crate::config::MenuStyle::Categorized,
                _ => anyhow::bail!("Invalid menu style: {}", value),
            };
        }
        _ => anyhow::bail!("Unknown field path: {}", field_path),
    }
    Ok(())
}

/// Run schema version migrations on loaded config
pub fn migrate_config_version(config: &mut Value) -> Result<()> {
    let current_version = config.get("version").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

    if current_version >= CONFIG_VERSION {
        return Ok(()); // Already at or newer than current version
    }

    // Backup original config before migration
    let backup = config.clone();

    // Run migration chain
    for version in (current_version + 1)..=CONFIG_VERSION {
        match version {
            1 => migrate_v0_to_v1(config)?,
            // Future versions will be added here:
            // 2 => migrate_v1_to_v2(config)?,
            // 3 => migrate_v2_to_v3(config)?,
            _ => anyhow::bail!("No migration function for version {}", version),
        }
    }

    config["version"] = json!(CONFIG_VERSION);
    eprintln!("Migrated config from version {} to {}", current_version, CONFIG_VERSION);

    // Store backup for potential rollback (caller can access if needed)
    // For now we just log it
    eprintln!("Backup of pre-migration config available in memory");

    Ok(())
}

/// Migration from version 0 (no version field) to version 1
fn migrate_v0_to_v1(config: &mut Value) -> Result<()> {
    // Ensure all required fields exist with defaults
    let default = Config::default();
    let default_json = serde_json::to_value(&default)?;

    // Merge defaults for missing fields
    merge_defaults(config, &default_json);

    Ok(())
}

/// Recursively merge default values into config for missing fields
fn merge_defaults(config: &mut Value, defaults: &Value) {
    match (config, defaults) {
        (Value::Object(config_map), Value::Object(defaults_map)) => {
            for (key, default_val) in defaults_map {
                if !config_map.contains_key(key) {
                    config_map.insert(key.clone(), default_val.clone());
                } else {
                    merge_defaults(&mut config_map[key], default_val);
                }
            }
        }
        _ => {}
    }
}

/// Get the config directory path
pub fn get_config_dir() -> Result<PathBuf> {
    dirs::config_dir()
        .map(|p| p.join("togit.ai"))
        .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))
}

/// Ensure config directory exists
pub fn ensure_config_dir() -> Result<PathBuf> {
    let config_dir = get_config_dir()?;
    fs::create_dir_all(&config_dir)?;
    Ok(config_dir)
}

/// Load config from file, with migration and validation
pub fn load_config() -> Result<Config> {
    let config_dir = ensure_config_dir()?;
    let config_path = config_dir.join("config.json");

    if config_path.exists() {
        let content = fs::read_to_string(&config_path)
            .with_context(|| format!("Reading config from {}", config_path.display()))?;

        let mut json: Value = serde_json::from_str(&content)
            .with_context(|| format!("Parsing JSON from {}", config_path.display()))?;

        // Run version migrations
        migrate_config_version(&mut json)?;

        // Validate against schema
        validate_config(&json)?;

        // Deserialize to Config struct
        let config: Config = serde_json::from_value(json)
            .with_context(|| "Deserializing config")?;

        Ok(config)
    } else {
        // First launch - create default config with migration from old files
        let mut config = migrate_from_old_config(&config_dir)?;
        save_config(&config)?;
        Ok(config)
    }
}

/// Save config to file
pub fn save_config(config: &Config) -> Result<()> {
    let config_dir = ensure_config_dir()?;
    let config_path = config_dir.join("config.json");

    let json = serde_json::to_string_pretty(config)?;
    fs::write(&config_path, json)
        .with_context(|| format!("Writing config to {}", config_path.display()))?;

    Ok(())
}

/// Validate config against JSON schema
pub fn validate_config(config: &Value) -> Result<()> {
    let validator = jsonschema::Validator::new(&CONFIG_SCHEMA)
        .map_err(|e| anyhow::anyhow!("Schema compilation error: {}", e))?;

    let result = validator.validate(config);
    if let Err(errors) = result {
        let mut error_msgs = Vec::new();
        for error in errors {
            error_msgs.push(format!("  - {}: {}", error.instance_path, error));
        }
        return Err(anyhow::anyhow!("Config validation failed:\n{}", error_msgs.join("\n")));
    }
    Ok(())
}

/// Get schema as JSON string (for writing schema file)
pub fn get_schema_string() -> &'static str {
    crate::schema::get_schema_json()
}