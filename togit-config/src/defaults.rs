use crate::config::Config;
use std::collections::HashMap;
use std::path::PathBuf;

/// Generate default configuration
pub fn generate_default_config() -> Config {
    let mut config = Config::default();
    let mut action_commands = HashMap::new();
    action_commands.insert(
        "revisiongraph".to_string(),
        "wine {tool:revisiongraph} -command revisiongraph -path {path}".to_string(),
    );
    action_commands.insert(
        "tortoiselog".to_string(),
        "wine {tool:revisiongraph} -command log -path {path}".to_string(),
    );
    config.action_commands = action_commands;
    config
}

/// Get default config directory path
pub fn get_default_config_dir() -> PathBuf {
    dirs::config_dir()
        .map(|p| p.join("togit.ai"))
        .unwrap_or_else(|| PathBuf::from("/tmp/togit.ai"))
}

/// Get default config file path
pub fn get_default_config_path() -> PathBuf {
    get_default_config_dir().join("config.json")
}

/// Get default schema file path
pub fn get_default_schema_path() -> PathBuf {
    get_default_config_dir().join("config.schema.json")
}

/// Write default config and schema files
pub fn write_default_files() -> anyhow::Result<()> {
    let config_dir = get_default_config_dir();
    std::fs::create_dir_all(&config_dir)?;

    let config = generate_default_config();
    let config_json = serde_json::to_string_pretty(&config)?;
    std::fs::write(config_dir.join("config.json"), config_json)?;

    let schema_json = crate::schema::get_schema_json();
    std::fs::write(config_dir.join("config.schema.json"), schema_json)?;

    Ok(())
}