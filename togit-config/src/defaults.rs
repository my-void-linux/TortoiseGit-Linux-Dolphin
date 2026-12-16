use crate::config::Config;
use std::collections::HashMap;
use std::path::PathBuf;

/// Generate default configuration.
/// Mirrors the shipped live config exactly: if config.json is erased, the
/// recreated file is identical in content (JSON object key order may vary),
/// with home-relative tool paths resolved against the current machine's
/// home directory instead of a baked-in username.
pub fn generate_default_config() -> anyhow::Result<Config> {
    let home = dirs::home_dir()
        .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;
    let mut config = Config::default();

    let mut tool_paths = HashMap::new();
    tool_paths.insert("gitk".to_string(), "gitk".to_string());
    tool_paths.insert("log".to_string(), "/usr/bin/gitk".to_string());
    tool_paths.insert("gitGui".to_string(), "git-gui".to_string());
    tool_paths.insert(
        "diff".to_string(),
        home.join(".local/bin/bcompare").to_string_lossy().into_owned(),
    );
    tool_paths.insert("git".to_string(), "git".to_string());
    tool_paths.insert("terminal".to_string(), "kitty".to_string());
    tool_paths.insert(
        "TortoiseGit".to_string(),
        home.join(".wine/drive_c/Program Files/TortoiseGit/bin/TortoiseGitProc.exe")
            .to_string_lossy()
            .into_owned(),
    );
    config.tool_paths.map = tool_paths;

    let mut menus = HashMap::new();
    menus.insert("Repository".to_string(), vec![
        "open".to_string(), "fetch".to_string(), "status".to_string(),
        "log".to_string(), "tortoiselog".to_string(), "commit".to_string(), "pull".to_string(),
        "push".to_string(), "diff".to_string(), "rebase".to_string(), "config".to_string(),
    ]);
    menus.insert("Settings".to_string(), vec![
        "gitignore".to_string(), "remove".to_string(), "settings".to_string(),
        "revisiongraph".to_string(),
    ]);
    menus.insert("Stash".to_string(), vec![
        "stash list".to_string(), "stash push".to_string(), "stash pop".to_string(),
        "stash drop".to_string(), "stash apply".to_string(),
    ]);
    menus.insert("Branch".to_string(), vec![
        "branch".to_string(), "merge".to_string(), "cherrypick".to_string(),
    ]);
    config.menus = menus;

    let mut action_commands = HashMap::new();
    action_commands.insert(
        "revisiongraph".to_string(),
        "wine {tool:TortoiseGit} -command revisiongraph -path {path}".to_string(),
    );
    action_commands.insert(
        "tortoiselog".to_string(),
        "wine {tool:TortoiseGit} -command log -path {path}".to_string(),
    );
    config.action_commands = action_commands;
    Ok(config)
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

    let config = generate_default_config()?;
    let config_json = serde_json::to_string_pretty(&config)?;
    std::fs::write(config_dir.join("config.json"), config_json)?;

    let schema_json = crate::schema::get_schema_json();
    std::fs::write(config_dir.join("config.schema.json"), schema_json)?;

    Ok(())
}