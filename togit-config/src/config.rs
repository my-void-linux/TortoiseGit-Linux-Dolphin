use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Configuration version for migration support
pub const CONFIG_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub version: u32,
    pub menu_style: MenuStyle,
    pub group_name: Option<String>,
    pub tool_paths: ToolPaths,
    pub action_visibility: ActionVisibility,
    pub custom_commands: Vec<CustomCommand>,
    #[serde(default = "default_menus")]
    pub menus: HashMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub action_commands: HashMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            menu_style: MenuStyle::default(),
            group_name: None,
            tool_paths: ToolPaths::default(),
            action_visibility: ActionVisibility::default(),
            custom_commands: Vec::new(),
            menus: default_menus(),
            action_commands: HashMap::new(),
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolPaths {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revisiongraph: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tortoisegit: Option<String>,
    #[serde(default = "default_git")]
    pub git: String,
    #[serde(default = "default_git_gui")]
    pub git_gui: String,
    #[serde(default = "default_gitk")]
    pub gitk: String,
}

impl Default for ToolPaths {
    fn default() -> Self {
        Self {
            diff: None,
            log: None,
            revisiongraph: None,
            tortoisegit: None,
            git: default_git(),
            git_gui: default_git_gui(),
            gitk: default_gitk(),
        }
    }
}

fn default_git() -> String {
    "git".to_string()
}

fn default_git_gui() -> String {
    "git-gui".to_string()
}

fn default_gitk() -> String {
    "gitk".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActionVisibility {
    #[serde(default = "default_true")]
    pub init: bool,
    #[serde(default = "default_true")]
    pub clone: bool,
    #[serde(default = "default_true")]
    pub open: bool,
    #[serde(default = "default_true")]
    pub fetch: bool,
    #[serde(default = "default_true")]
    pub status: bool,
    #[serde(default = "default_true")]
    pub log: bool,
    #[serde(default = "default_true")]
    pub commit: bool,
    #[serde(default = "default_true")]
    pub pull: bool,
    #[serde(default = "default_true")]
    pub push: bool,
    #[serde(default = "default_true")]
    pub diff: bool,
    #[serde(default = "default_true")]
    pub repostatus: bool,
    #[serde(default = "default_true")]
    pub rebase: bool,
    #[serde(default = "default_true")]
    pub stash_list: bool,
    #[serde(default = "default_true")]
    pub stash_push: bool,
    #[serde(default = "default_true")]
    pub stash_pop: bool,
    #[serde(default = "default_true")]
    pub stash_drop: bool,
    #[serde(default = "default_true")]
    pub stash_apply: bool,
    #[serde(default = "default_true")]
    pub branch: bool,
    #[serde(default = "default_true")]
    pub merge: bool,
    #[serde(default = "default_true")]
    pub cherrypick: bool,
    #[serde(default = "default_true")]
    pub gitignore: bool,
    #[serde(default = "default_true")]
    pub remove: bool,
    #[serde(default = "default_true")]
    pub config: bool,
    #[serde(default = "default_true")]
    pub revisiongraph: bool,
    #[serde(default = "default_true")]
    pub about: bool,
    #[serde(default = "default_true")]
    pub settings: bool,
}

impl Default for ActionVisibility {
    fn default() -> Self {
        Self {
            init: true,
            clone: true,
            open: true,
            fetch: true,
            status: true,
            log: true,
            commit: true,
            pull: true,
            push: true,
            diff: true,
            repostatus: true,
            rebase: true,
            stash_list: true,
            stash_push: true,
            stash_pop: true,
            stash_drop: true,
            stash_apply: true,
            branch: true,
            merge: true,
            cherrypick: true,
            gitignore: true,
            remove: true,
            config: true,
            revisiongraph: true,
            about: true,
            settings: true,
        }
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
        "gitignore".to_string(), "remove".to_string(), "settings".to_string(), "about".to_string(),
    ]);
    m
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
    pub fn get_tool_path(&self, tool: Tool) -> Option<&str> {
        match tool {
            Tool::Diff => self.tool_paths.diff.as_deref(),
            Tool::Log => self.tool_paths.log.as_deref(),
            Tool::RevisionGraph => self.tool_paths.revisiongraph.as_deref(),
            Tool::TortoiseGit => self.tool_paths.tortoisegit.as_deref(),
            Tool::Git => Some(&self.tool_paths.git),
            Tool::GitGui => Some(&self.tool_paths.git_gui),
            Tool::Gitk => Some(&self.tool_paths.gitk),
        }
    }

    pub fn is_action_visible(&self, action: Action) -> bool {
        match action {
            Action::Init => self.action_visibility.init,
            Action::Clone => self.action_visibility.clone,
            Action::Open => self.action_visibility.open,
            Action::Fetch => self.action_visibility.fetch,
            Action::Status => self.action_visibility.status,
            Action::Log => self.action_visibility.log,
            Action::Commit => self.action_visibility.commit,
            Action::Pull => self.action_visibility.pull,
            Action::Push => self.action_visibility.push,
            Action::Diff => self.action_visibility.diff,
            Action::Repostatus => self.action_visibility.repostatus,
            Action::Rebase => self.action_visibility.rebase,
            Action::StashList => self.action_visibility.stash_list,
            Action::StashPush => self.action_visibility.stash_push,
            Action::StashPop => self.action_visibility.stash_pop,
            Action::StashDrop => self.action_visibility.stash_drop,
            Action::StashApply => self.action_visibility.stash_apply,
            Action::Branch => self.action_visibility.branch,
            Action::Merge => self.action_visibility.merge,
            Action::Cherrypick => self.action_visibility.cherrypick,
            Action::Gitignore => self.action_visibility.gitignore,
            Action::Remove => self.action_visibility.remove,
            Action::Config => self.action_visibility.config,
            Action::RevisionGraph => self.action_visibility.revisiongraph,
            Action::About => self.action_visibility.about,
            Action::Settings => self.action_visibility.settings,
        }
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Diff,
    Log,
    RevisionGraph,
    TortoiseGit,
    Git,
    GitGui,
    Gitk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Init,
    Clone,
    Open,
    Fetch,
    Status,
    Log,
    Commit,
    Pull,
    Push,
    Diff,
    Repostatus,
    Rebase,
    StashList,
    StashPush,
    StashPop,
    StashDrop,
    StashApply,
    Branch,
    Merge,
    Cherrypick,
    Gitignore,
    Remove,
    Config,
    RevisionGraph,
    About,
    Settings,
}