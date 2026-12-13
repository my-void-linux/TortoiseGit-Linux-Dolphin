//! togit-config: Configuration library for togit.ai
//!
//! Provides JSON config with schema validation, migration from old formats,
//! and C FFI for integration with C++ plugins.

pub mod cli;
pub mod config;
pub mod defaults;
pub mod ffi;
pub mod migration;
pub mod schema;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::migration::{validate_config, load_config};
    use serde_json::json;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.version, 1);
        assert!(matches!(config.menu_style, crate::config::MenuStyle::Categorized));
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(json["version"], 1);
        assert_eq!(json["menuStyle"], "categorized");
    }

    #[test]
    fn test_schema_validation_valid() {
        let config = Config::default();
        let json = serde_json::to_value(&config).unwrap();
        assert!(validate_config(&json).is_ok());
    }

    #[test]
    fn test_schema_validation_invalid_menu_style() {
        let json = json!({
            "version": 1,
            "menuStyle": "invalid",
            "toolPaths": {},
            "actionVisibility": {},
            "customCommands": []
        });
        assert!(validate_config(&json).is_err());
    }

    #[test]
    fn test_tool_paths() {
        let config = Config::default();
        assert_eq!(config.get_tool_path_by_name("git"), Some("git"));
        assert_eq!(config.get_tool_path_by_name("gitGui"), Some("git-gui"));
        assert_eq!(config.get_tool_path_by_name("gitk"), Some("gitk"));
        assert_eq!(config.get_tool_path_by_name("diff"), None);
        let mut config = config;
        config.tool_paths.set("mytool", "/opt/mytool");
        assert_eq!(config.get_tool_path_by_name("mytool"), Some("/opt/mytool"));
        assert!(config.tool_paths.remove("mytool"));
        assert_eq!(config.get_tool_path_by_name("mytool"), None);
    }

    #[test]
    fn test_action_visibility() {
        let config = Config::default();
        assert!(config.is_action_visible(crate::config::Action::Init));
        assert!(config.is_action_visible(crate::config::Action::Status));
        assert!(config.is_action_visible(crate::config::Action::Settings));
    }
}