use lazy_static::lazy_static;
use serde_json::Value;

lazy_static! {
    pub static ref CONFIG_SCHEMA: Value = serde_json::from_str(CONFIG_SCHEMA_STR).expect("Invalid schema JSON");
}

const CONFIG_SCHEMA_STR: &str = r#"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "togit.ai Configuration",
  "type": "object",
  "additionalProperties": false,
  "required": ["version", "menuStyle", "toolPaths", "actionVisibility", "customCommands"],
  "properties": {
    "version": { "type": "integer", "const": 1 },
    "menuStyle": { "type": "string", "enum": ["flat", "categorized"], "default": "categorized" },
    "groupName": { "type": ["string", "null"], "default": null, "description": "Name of submenu group for all actions (except 'about'). If null, actions are at top level." },
    "toolPaths": {
      "type": "object",
      "description": "Open registry of tool names to executable paths. Any string key is allowed; consumers look tools up by name. Known keys: diff (BeyondCompare), log (gitk), TortoiseGit (TortoiseGitProc.exe via Wine), tortoisegit (tortoiseGitCmd script), git, gitGui, gitk.",
      "additionalProperties": { "type": ["string", "null"] },
      "properties": {
        "diff": { "type": ["string", "null"], "description": "Path to BeyondCompare (bcompare)" },
        "log": { "type": ["string", "null"], "description": "Path to gitk" },
        "TortoiseGit": { "type": ["string", "null"], "description": "Path to TortoiseGitProc.exe (Wine); referenced as {tool:TortoiseGit} by revisiongraph/tortoiselog templates" },
        "tortoisegit": { "type": ["string", "null"], "description": "Path to tortoiseGitCmd script (optional; used by togit.ai rebase if configured)" },
        "git": { "type": "string", "default": "git" },
        "gitGui": { "type": "string", "default": "git-gui" },
        "gitk": { "type": "string", "default": "gitk" }
      }
    },
    "actionVisibility": {
      "type": "object",
      "description": "Show/hide specific actions in menu",
      "additionalProperties": { "type": "boolean" },
      "properties": {
        "init": { "type": "boolean", "default": true },
        "clone": { "type": "boolean", "default": true },
        "open": { "type": "boolean", "default": true },
        "fetch": { "type": "boolean", "default": true },
        "status": { "type": "boolean", "default": true },
        "log": { "type": "boolean", "default": true },
        "commit": { "type": "boolean", "default": true },
        "pull": { "type": "boolean", "default": true },
        "push": { "type": "boolean", "default": true },
        "diff": { "type": "boolean", "default": true },
        "repostatus": { "type": "boolean", "default": true },
        "rebase": { "type": "boolean", "default": true },
        "stashList": { "type": "boolean", "default": true },
        "stashPush": { "type": "boolean", "default": true },
        "stashPop": { "type": "boolean", "default": true },
        "stashDrop": { "type": "boolean", "default": true },
        "stashApply": { "type": "boolean", "default": true },
        "branch": { "type": "boolean", "default": true },
        "merge": { "type": "boolean", "default": true },
        "cherrypick": { "type": "boolean", "default": true },
        "gitignore": { "type": "boolean", "default": true },
        "remove": { "type": "boolean", "default": true },
        "config": { "type": "boolean", "default": true },
        "revisiongraph": { "type": "boolean", "default": true },
        "about": { "type": "boolean", "default": true },
        "settings": { "type": "boolean", "default": true }
      }
    },
    "customCommands": {
      "type": "array",
      "description": "User-defined commands that appear in menu",
      "items": {
        "type": "object",
        "required": ["name", "command", "context"],
        "properties": {
          "name": { "type": "string", "description": "Display name in menu" },
          "command": { "type": "string", "description": "Command to execute (can use {path} placeholder)" },
          "icon": { "type": ["string", "null"], "description": "Icon name from theme" },
          "context": { "type": "string", "enum": ["git-repo", "non-git-dir", "file-in-repo", "always"], "description": "When to show this action" },
          "submenu": { "type": ["string", "null"], "description": "Submenu name for categorized style" }
        }
      }
    },
    "menus": {
      "type": "object",
      "description": "Maps group names to arrays of action IDs. Actions not in any group appear at top level.",
      "additionalProperties": {
        "type": "array",
        "items": { "type": "string" }
      }
    },
    "actionCommands": {
      "type": "object",
      "description": "Command templates for built-in actions. Supports {tool:<key>} (path of toolPaths.<key>, shell-quoted) and {path} (target path, shell-quoted) placeholders.",
      "additionalProperties": {
        "type": "string"
      }
    }
  }
}"#;

pub fn get_schema_json() -> &'static str {
    CONFIG_SCHEMA_STR
}

pub fn get_schema_value() -> &'static Value {
    &CONFIG_SCHEMA
}