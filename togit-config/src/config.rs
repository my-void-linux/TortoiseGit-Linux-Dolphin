use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Configuration version. Still 1: pre-production, breaking shape changes
/// are made in place (configs are erased and recreated, no migration chain).
pub const CONFIG_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub version: u32,
    pub menu_style: MenuStyle,
    pub group_name: Option<String>,
    pub tool_paths: ToolPaths,
    pub custom_commands: Vec<CustomCommand>,
    #[serde(default = "default_menus")]
    pub menus: HashMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub action_commands: HashMap<String, String>,
    /// Action catalogue: IDs, display names, and visibility keys.
    /// Single source of truth for item names (JSON, not code): the TUI and
    /// the Dolphin plugin read names from here. Icons stay in the plugin.
    #[serde(default = "default_actions")]
    pub actions: Vec<ActionDef>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            menu_style: MenuStyle::default(),
            group_name: None,
            tool_paths: ToolPaths::default(),
            custom_commands: Vec::new(),
            menus: default_menus(),
            action_commands: HashMap::new(),
            actions: default_actions(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MenuStyle {
    Flat,
    Categorized,
}

impl Default for MenuStyle {
    fn default() -> Self {
        MenuStyle::Categorized
    }
}

fn de_string_map<'de, D>(deserializer: D) -> Result<HashMap<String, String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let m = HashMap::<String, Option<String>>::deserialize(deserializer)?;
    Ok(m.into_iter()
        .filter_map(|(k, v)| v.map(|s| (k, s)))
        .collect())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(transparent)]
pub struct ToolPaths {
    #[serde(flatten, deserialize_with = "de_string_map")]
    pub map: HashMap<String, String>,
}

impl ToolPaths {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(|s| s.as_str()).filter(|s| !s.is_empty())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.map.insert(key.to_string(), value.to_string());
    }

    pub fn remove(&mut self, key: &str) -> bool {
        self.map.remove(key).is_some()
    }

    pub fn ensure_defaults(&mut self) {
        for (k, v) in [("git", "git"), ("gitGui", "git-gui"), ("gitk", "gitk")] {
            self.map.entry(k.to_string()).or_insert_with(|| v.to_string());
        }
    }
}

impl Default for ToolPaths {
    fn default() -> Self {
        let mut paths = Self { map: HashMap::new() };
        paths.ensure_defaults();
        paths
    }
}

impl std::ops::Deref for ToolPaths {
    type Target = HashMap<String, String>;
    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

fn default_true() -> bool {
    true
}

fn default_menus() -> HashMap<String, Vec<String>> {
    let mut m = HashMap::new();
    m.insert("Repository".to_string(), vec![
        "open".to_string(), "fetch".to_string(), "status".to_string(),
        "log".to_string(), "tortoiselog".to_string(), "commit".to_string(), "pull".to_string(),
        "push".to_string(), "diff".to_string(), "rebase".to_string(),
        "revisiongraph".to_string(), "config".to_string(),
    ]);
    m.insert("Stash".to_string(), vec![
        "stash list".to_string(), "stash push".to_string(), "stash pop".to_string(),
        "stash drop".to_string(), "stash apply".to_string(),
    ]);
    m.insert("Branch".to_string(), vec![
        "branch".to_string(), "merge".to_string(), "cherrypick".to_string(),
    ]);
    m.insert("Settings".to_string(), vec![
        "gitignore".to_string(), "remove".to_string(), "settings".to_string(),
    ]);
    m
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActionDef {
    /// Action ID as used in `menus` (e.g. "stash list", "revisiongraph").
    pub id: String,
    /// Display name shown in menus/TUI.
    pub name: String,
    /// Show this action in menus (hiding is per-action, unlike placement in `menus`).
    #[serde(default = "default_true")]
    pub visible: bool,
}

/// Built-in action catalogue used when a config has no `actions` field.
pub fn default_actions() -> Vec<ActionDef> {
    let defs: [(&str, &str); 27] = [
        ("init", "Init Here"),
        ("clone", "Clone"),
        ("open", "Open Repo"),
        ("fetch", "Fetch"),
        ("status", "Status"),
        ("log", "Log (gitk)"),
        ("tortoiselog", "Log (tortoise)"),
        ("commit", "Commit"),
        ("pull", "Pull"),
        ("push", "Push"),
        ("diff", "Diff"),
        ("repostatus", "Diff"),
        ("rebase", "Rebase"),
        ("stash list", "Stash List"),
        ("stash push", "Stash Push"),
        ("stash pop", "Stash Pop"),
        ("stash drop", "Stash Drop"),
        ("stash apply", "Stash Apply"),
        ("branch", "Branch/Tag"),
        ("merge", "Merge"),
        ("cherrypick", "Cherry Pick"),
        ("gitignore", "Add to .gitignore"),
        ("remove", "Delete"),
        ("config", "Config"),
        ("revisiongraph", "Revision Graph"),
        ("about", "About"),
        ("settings", "Settings"),
    ];
    defs.iter()
        .map(|(id, name)| ActionDef {
            id: id.to_string(),
            name: name.to_string(),
            visible: true,
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomCommand {
    pub name: String,
    pub command: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub context: CommandContext,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submenu: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum CommandContext {
    GitRepo,
    NonGitDir,
    FileInRepo,
    Always,
}

impl Config {
    pub fn get_tool_path_by_name(&self, key: &str) -> Option<&str> {
        self.tool_paths.get(key)
    }

    /// Visibility comes from the actions catalogue: listed actions use
    /// their `visible` flag; unlisted IDs (custom actions) are visible.
    pub fn is_action_visible_by_id(&self, action_id: &str) -> bool {
        self.actions
            .iter()
            .find(|a| a.id == action_id)
            .map(|a| a.visible)
            .unwrap_or(true)
    }

    pub fn get_visible_custom_commands(&self, context: CommandContext) -> Vec<&CustomCommand> {
        self.custom_commands
            .iter()
            .filter(|cmd| cmd.context == context || cmd.context == CommandContext::Always)
            .collect()
    }

    pub fn get_action_command(&self, action_id: &str) -> Option<&str> {
        self.action_commands.get(action_id).map(|s| s.as_str())
    }

    /// Display name for an action ID from the JSON catalogue, if listed.
    pub fn get_action_name(&self, action_id: &str) -> Option<&str> {
        self.actions
            .iter()
            .find(|a| a.id == action_id)
            .map(|a| a.name.as_str())
    }
}
