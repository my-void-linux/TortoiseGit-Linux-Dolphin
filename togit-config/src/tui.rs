//! Terminal UI for togit-config: edit the live config interactively.
//! Backend (load/save/validate) is shared with the CLI; this is frontend only.

use crate::config::{Config, MenuStyle};
use crate::migration::{load_config, save_config, validate_config};
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};
use std::io::{IsTerminal, Stdout};
use std::path::PathBuf;

const CATEGORIES: [&str; 5] = ["General", "Tools", "Menus", "Visibility", "Action Commands"];
const CAT_GENERAL: usize = 0;
const CAT_TOOLS: usize = 1;
const CAT_MENUS: usize = 2;
const CAT_VISIBILITY: usize = 3;
const CAT_COMMANDS: usize = 4;

/// Action IDs, display names, and visible flags are read from the JSON
/// `actions` catalogue (config.actions) at runtime — no item names live
/// in this code.

#[derive(Clone, Debug, PartialEq)]
enum Item {
    MenuStyle,
    GroupName,
    Tool(String),
    ActionCommand(String),
    Visibility(String),
    MenuAction(String),
}

impl Item {
    fn label(&self, config: &Config) -> String {
        match self {
            Item::MenuStyle => format!(
                "menuStyle          {}",
                match config.menu_style {
                    MenuStyle::Flat => "flat",
                    MenuStyle::Categorized => "categorized",
                }
            ),
            Item::GroupName => format!(
                "groupName          {}",
                config.group_name.as_deref().unwrap_or("(none)")
            ),
            Item::Tool(k) => format!("{:<14} {}", k, config.tool_paths.get(k).unwrap_or("")),
            Item::ActionCommand(k) => {
                format!("{:<14} {}", k, config.action_commands.get(k).map(|s| s.as_str()).unwrap_or(""))
            }
            Item::Visibility(id) => {
                let name = config.get_action_name(id).unwrap_or(id.as_str());
                let shown = config.is_action_visible_by_id(id);
                format!("{:<18} {:<14} {}", name, id, if shown { "shown" } else { "hidden" })
            }
            Item::MenuAction(a) => {
                let group = menu_group_of(config, a).unwrap_or("(top-level)");
                match config.get_action_name(a) {
                    Some(name) if name != a.as_str() => {
                        format!("{:<18} {:<14} {}", name, a, group)
                    }
                    _ => format!("{:<14} {}", a, group),
                }
            }
        }
    }

    /// Current editable text for text-edit targets ("" for non-text items).
    fn edit_text(&self, config: &Config) -> String {
        match self {
            Item::GroupName => config.group_name.clone().unwrap_or_default(),
            Item::Tool(k) => config.tool_paths.get(k).unwrap_or("").to_string(),
            Item::ActionCommand(k) => config.action_commands.get(k).cloned().unwrap_or_default(),
            Item::MenuAction(a) => menu_group_of(config, a).unwrap_or("").to_string(),
            _ => String::new(),
        }
    }

    fn is_toggle(&self) -> bool {
        matches!(self, Item::MenuStyle | Item::Visibility(_))
    }
}

#[derive(Clone, Debug, PartialEq)]
enum EditTarget {
    GroupName,
    ToolValue(String),
    ToolNewKey,
    ToolNewValue(String),
    CommandValue(String),
    CommandNewKey,
    CommandNewValue(String),
    MenuGroup(String),
}

/// Group containing `action`, if any. Placement is user-owned data:
/// an action in no group renders top-level (this is how About's default
/// top-level placement is expressed, and how the user moves it).
pub fn menu_group_of<'a>(config: &'a Config, action: &str) -> Option<&'a str> {
    config
        .menus
        .iter()
        .find(|(_, actions)| actions.iter().any(|a| a == action))
        .map(|(g, _)| g.as_str())
}

/// Move `action` into `group` (creating it), or ungroup it when `group` is
/// empty/whitespace. Removes it from every other group first.
pub fn set_menu_group(config: &mut Config, action: &str, group: &str) {
    for actions in config.menus.values_mut() {
        actions.retain(|a| a != action);
    }
    let group = group.trim();
    if !group.is_empty() {
        config
            .menus
            .entry(group.to_string())
            .or_default()
            .push(action.to_string());
    }
}

fn items_for(config: &Config, category: usize) -> Vec<Item> {
    match category {
        CAT_GENERAL => vec![Item::MenuStyle, Item::GroupName],
        CAT_TOOLS => {
            let mut keys: Vec<String> = config.tool_paths.map.keys().cloned().collect();
            keys.sort();
            keys.into_iter().map(Item::Tool).collect()
        }
        CAT_MENUS => {
            // Catalogue order from JSON, plus any menus-only IDs appended.
            let mut actions: Vec<String> =
                config.actions.iter().map(|a| a.id.clone()).collect();
            for group_actions in config.menus.values() {
                for a in group_actions {
                    if !actions.contains(a) {
                        actions.push(a.clone());
                    }
                }
            }
            actions.into_iter().map(Item::MenuAction).collect()
        }
        CAT_VISIBILITY => {
            // Every catalogue action has a visible flag (incl. tortoiselog).
            config
                .actions
                .iter()
                .map(|a| Item::Visibility(a.id.clone()))
                .collect()
        }
        CAT_COMMANDS => {
            let mut keys: Vec<String> = config.action_commands.keys().cloned().collect();
            keys.sort();
            keys.into_iter().map(Item::ActionCommand).collect()
        }
        _ => Vec::new(),
    }
}

fn apply_toggle(config: &mut Config, item: &Item) {
    match item {
        Item::MenuStyle => {
            config.menu_style = match config.menu_style {
                MenuStyle::Flat => MenuStyle::Categorized,
                MenuStyle::Categorized => MenuStyle::Flat,
            }
        }
        Item::Visibility(id) => {
            if let Some(def) = config.actions.iter_mut().find(|a| &a.id == id) {
                def.visible = !def.visible;
            }
        }
        _ => {}
    }
}

/// Commit a finished text edit. Returns the next edit target for two-step
/// "new entry" flows (key first, then value), or None when done.
fn apply_edit(config: &mut Config, target: &EditTarget, text: &str) -> Option<EditTarget> {
    match target {
        EditTarget::GroupName => {
            let t = text.trim();
            config.group_name = if t.is_empty() { None } else { Some(t.to_string()) };
            None
        }
        EditTarget::ToolValue(k) => {
            config.tool_paths.set(k, text);
            None
        }
        EditTarget::ToolNewKey => Some(EditTarget::ToolNewValue(text.trim().to_string())),
        EditTarget::ToolNewValue(k) => {
            if !k.is_empty() {
                config.tool_paths.set(k, text);
            }
            None
        }
        EditTarget::CommandValue(k) => {
            config.action_commands.insert(k.clone(), text.to_string());
            None
        }
        EditTarget::CommandNewKey => Some(EditTarget::CommandNewValue(text.trim().to_string())),
        EditTarget::CommandNewValue(k) => {
            if !k.is_empty() {
                config.action_commands.insert(k.clone(), text.to_string());
            }
            None
        }
        EditTarget::MenuGroup(action) => {
            set_menu_group(config, action, text);
            None
        }
    }
}

fn edit_target_for(item: &Item) -> Option<EditTarget> {
    match item {
        Item::GroupName => Some(EditTarget::GroupName),
        Item::Tool(k) => Some(EditTarget::ToolValue(k.clone())),
        Item::ActionCommand(k) => Some(EditTarget::CommandValue(k.clone())),
        Item::MenuAction(a) => Some(EditTarget::MenuGroup(a.clone())),
        _ => None,
    }
}

#[derive(PartialEq)]
enum Pane {
    Categories,
    Items,
}

struct App {
    config: Config,
    baseline: String,
    category: usize,
    item_sel: [usize; 5],
    pane: Pane,
    editing: Option<(EditTarget, String)>,
    status: String,
    help: bool,
    quit: bool,
}

impl App {
    fn new(config: Config) -> Self {
        let baseline = serde_json::to_string(&config).unwrap_or_default();
        App {
            config,
            baseline,
            category: 0,
            item_sel: [0; 5],
            pane: Pane::Categories,
            editing: None,
            status: String::new(),
            help: false,
            quit: false,
        }
    }

    fn dirty(&self) -> bool {
        serde_json::to_string(&self.config).unwrap_or_default() != self.baseline
    }

    fn items(&self) -> Vec<Item> {
        items_for(&self.config, self.category)
    }

    fn selected_item(&self) -> Option<Item> {
        let items = self.items();
        items.get(self.item_sel[self.category]).cloned()
    }

    fn clamp_selection(&mut self) {
        let len = self.items().len();
        let sel = &mut self.item_sel[self.category];
        if len == 0 {
            *sel = 0;
        } else if *sel >= len {
            *sel = len - 1;
        }
    }

    fn save(&mut self, path: &Option<PathBuf>) -> Result<()> {
        let json = serde_json::to_value(&self.config)?;
        validate_config(&json)?;
        match path {
            Some(p) => std::fs::write(p, serde_json::to_string_pretty(&self.config)?)
                .map_err(|e| anyhow::anyhow!("Writing {}: {}", p.display(), e))?,
            None => save_config(&self.config)?,
        }
        self.baseline = serde_json::to_string(&self.config).unwrap_or_default();
        self.status = "Saved.".to_string();
        Ok(())
    }

    fn on_key(&mut self, key: KeyEvent, path: &Option<PathBuf>) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        // Text edit mode captures all keys.
        if let Some((target, buf)) = self.editing.clone() {
            match key.code {
                KeyCode::Esc => self.editing = None,
                KeyCode::Enter => {
                    match apply_edit(&mut self.config, &target, &buf) {
                        Some(next) => self.editing = Some((next, String::new())),
                        None => self.editing = None,
                    }
                    self.clamp_selection();
                }
                KeyCode::Backspace => {
                    let mut buf = buf;
                    buf.pop();
                    self.editing = Some((target, buf));
                }
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    let mut buf = buf;
                    buf.push(c);
                    self.editing = Some((target, buf));
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') => {
                if self.dirty() {
                    self.status = "Unsaved changes: press s to save, Q to quit anyway.".to_string();
                } else {
                    self.quit = true;
                }
            }
            KeyCode::Char('Q') => self.quit = true,
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Err(e) = self.save(path) {
                    self.status = format!("Save failed: {}", e);
                }
            }
            KeyCode::Char('s') => {
                if let Err(e) = self.save(path) {
                    self.status = format!("Save failed: {}", e);
                }
            }
            KeyCode::Char('?') => self.help = !self.help,
            KeyCode::Esc => {
                if self.help {
                    self.help = false;
                } else {
                    self.pane = Pane::Categories;
                }
            }
            KeyCode::Tab => {
                self.pane = if self.pane == Pane::Categories { Pane::Items } else { Pane::Categories }
            }
            KeyCode::Up | KeyCode::Char('k') => self.move_sel(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_sel(1),
            KeyCode::Right | KeyCode::Char('l') => self.pane = Pane::Items,
            KeyCode::Left | KeyCode::Char('h') => self.pane = Pane::Categories,
            KeyCode::Enter => self.activate(path),
            KeyCode::Char(' ') if self.pane == Pane::Items => {
                if let Some(item) = self.selected_item() {
                    if item.is_toggle() {
                        apply_toggle(&mut self.config, &item);
                    }
                }
            }
            KeyCode::Char('a') if self.pane == Pane::Items => match self.category {
                CAT_TOOLS => self.editing = Some((EditTarget::ToolNewKey, String::new())),
                CAT_COMMANDS => self.editing = Some((EditTarget::CommandNewKey, String::new())),
                _ => {}
            },
            KeyCode::Char('d') if self.pane == Pane::Items => {
                if let Some(item) = self.selected_item() {
                    match &item {
                        Item::Tool(k) => {
                            self.config.tool_paths.remove(k);
                        }
                        Item::ActionCommand(k) => {
                            self.config.action_commands.remove(k);
                        }
                        _ => {}
                    }
                    self.clamp_selection();
                }
            }
            _ => {}
        }
    }

    fn move_sel(&mut self, delta: i32) {
        match self.pane {
            Pane::Categories => {
                let n = CATEGORIES.len() as i32;
                let next = (self.category as i32 + delta).rem_euclid(n);
                self.category = next as usize;
                self.clamp_selection();
            }
            Pane::Items => {
                let len = self.items().len();
                if len == 0 {
                    return;
                }
                let sel = &mut self.item_sel[self.category];
                let next = (*sel as i32 + delta).rem_euclid(len as i32);
                *sel = next as usize;
            }
        }
    }

    fn activate(&mut self, _path: &Option<PathBuf>) {
        if self.pane == Pane::Categories {
            self.pane = Pane::Items;
            return;
        }
        let Some(item) = self.selected_item() else { return };
        if item.is_toggle() {
            apply_toggle(&mut self.config, &item);
        } else if let Some(target) = edit_target_for(&item) {
            let text = item.edit_text(&self.config);
            self.editing = Some((target, text));
        }
    }

    fn draw(&self, frame: &mut Frame) {
        let outer = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(3)])
            .split(frame.area());
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(20), Constraint::Min(0)])
            .split(outer[0]);

        let cat_items: Vec<ListItem> = CATEGORIES.iter().map(|c| ListItem::new(*c)).collect();
        let mut cat_state = ListState::default();
        cat_state.select(Some(self.category));
        let cat_title = if self.pane == Pane::Categories { "Categories (active)" } else { "Categories" };
        frame.render_stateful_widget(
            List::new(cat_items)
                .block(Block::default().borders(Borders::ALL).title(cat_title))
                .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
                .highlight_symbol("» "),
            cols[0],
            &mut cat_state,
        );

        let items = self.items();
        let mut lines: Vec<ListItem> = items.iter().map(|i| ListItem::new(i.label(&self.config))).collect();
        if let Some((_, buf)) = &self.editing {
            let sel = self.item_sel[self.category];
            if sel < lines.len() {
                let hint = format!("  = {}_", buf);
                lines[sel] = ListItem::new(format!("{}{}", items[sel].label(&self.config), hint));
            }
        }
        let mut item_state = ListState::default();
        if !items.is_empty() {
            item_state.select(Some(self.item_sel[self.category]));
        }
        let item_title = if self.pane == Pane::Items {
            format!("{} (active)", CATEGORIES[self.category])
        } else {
            CATEGORIES[self.category].to_string()
        };
        frame.render_stateful_widget(
            List::new(lines)
                .block(Block::default().borders(Borders::ALL).title(item_title))
                .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
                .highlight_symbol("» "),
            cols[1],
            &mut item_state,
        );

        let footer: String = if self.help {
            "Keys: ↑/↓ or j/k move · ←/→, Tab, Esc switch pane · Enter edit/toggle · Space toggle · a add (Tools/Commands) · d delete · s save · q quit (Q force) · ? help\nMenus screen: Enter edits the group name; empty = top-level (e.g. move 'about' into a group or back to top-level)."
                .to_string()
        } else if let Some((target, buf)) = &self.editing {
            format!("Editing {:?}: {}_   (Enter commit, Esc cancel)", target, buf)
        } else {
            let dirty = if self.dirty() { " [*unsaved]" } else { "" };
            let status = if self.status.is_empty() {
                "↑/↓ j/k move · Tab pane · Enter edit/toggle · s save · q quit · ? help".to_string()
            } else {
                self.status.clone()
            };
            format!("{}{}", status, dirty)
        };
        frame.render_widget(
            Paragraph::new(footer).block(Block::default().borders(Borders::ALL).title("togit-config")),
            outer[1],
        );
    }
}

fn load_for_tui(path: &Option<PathBuf>) -> Result<Config> {
    match path {
        Some(p) => {
            let content = std::fs::read_to_string(p)
                .map_err(|e| anyhow::anyhow!("Reading {}: {}", p.display(), e))?;
            let mut json: serde_json::Value = serde_json::from_str(&content)
                .map_err(|e| anyhow::anyhow!("Parsing {}: {}", p.display(), e))?;
            crate::migration::migrate_config_version(&mut json)?;
            validate_config(&json)?;
            let mut config: Config = serde_json::from_value(json)?;
            config.tool_paths.ensure_defaults();
            Ok(config)
        }
        None => load_config(),
    }
}

pub fn run_tui(config_path: Option<PathBuf>) -> Result<()> {
    if !std::io::stdout().is_terminal() || !std::io::stdin().is_terminal() {
        anyhow::bail!("TUI requires a terminal. Run 'togit-config tui' interactively, or use the CLI subcommands in scripts.");
    }
    let config = load_for_tui(&config_path)?;
    let mut app = App::new(config);

    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_loop(&mut terminal, &mut app, &config_path);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn run_loop(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut App, path: &Option<PathBuf>) -> Result<()> {
    while !app.quit {
        terminal.draw(|f| app.draw(f))?;
        if let Event::Key(key) = event::read()? {
            app.on_key(key, path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_placement_is_user_configurable() {
        let mut config = Config::default();
        // Default: about in no group => top-level placement.
        assert_eq!(menu_group_of(&config, "about"), None);
        // User moves it into a group.
        set_menu_group(&mut config, "about", "Settings");
        assert_eq!(menu_group_of(&config, "about"), Some("Settings"));
        assert!(config.menus["Settings"].contains(&"about".to_string()));
        // Moving again removes it from the previous group.
        set_menu_group(&mut config, "about", "Repository");
        assert!(!config.menus["Settings"].contains(&"about".to_string()));
        // Ungrouping (empty) returns it to top-level.
        set_menu_group(&mut config, "about", "");
        assert_eq!(menu_group_of(&config, "about"), None);
    }

    #[test]
    fn toggle_about_visibility() {
        let mut config = Config::default();
        assert!(config.is_action_visible_by_id("about"));
        apply_toggle(&mut config, &Item::Visibility("about".to_string()));
        assert!(!config.is_action_visible_by_id("about"));
        // Unlisted/custom IDs are visible by default.
        assert!(config.is_action_visible_by_id("no-such-action"));
    }

    #[test]
    fn edit_tool_and_command_values() {
        let mut config = Config::default();
        apply_edit(&mut config, &EditTarget::ToolValue("diff".to_string()), "/usr/bin/diff");
        assert_eq!(config.get_tool_path_by_name("diff"), Some("/usr/bin/diff"));
        let next = apply_edit(&mut config, &EditTarget::CommandNewKey, "rebase");
        assert_eq!(next, Some(EditTarget::CommandNewValue("rebase".to_string())));
        apply_edit(&mut config, &EditTarget::CommandNewValue("rebase".to_string()), "git rebase -i");
        assert_eq!(config.action_commands.get("rebase").map(|s| s.as_str()), Some("git rebase -i"));
    }

    #[test]
    fn catalogue_from_config_covers_defaults() {
        let config = Config::default();
        assert_eq!(config.get_action_name("stash list"), Some("Stash List"));
        assert_eq!(config.get_action_name("about"), Some("About"));
        // Every default menu ID exists in the catalogue.
        for actions in config.menus.values() {
            for id in actions {
                assert!(config.get_action_name(id).is_some(), "catalogue missing {}", id);
            }
        }
        // Every catalogue entry's visible flag toggles.
        for def in &config.actions {
            let mut c = config.clone();
            let before = c.is_action_visible_by_id(&def.id);
            apply_toggle(&mut c, &Item::Visibility(def.id.clone()));
            assert_eq!(c.is_action_visible_by_id(&def.id), !before, "action {}", def.id);
        }
        // TUI rows derive from the catalogue, not code constants.
        let menu_items = items_for(&config, CAT_MENUS);
        assert_eq!(menu_items.len(), config.actions.len());
        let vis_items = items_for(&config, CAT_VISIBILITY);
        assert_eq!(vis_items.len(), config.actions.len());
    }

    #[test]
    fn menu_style_toggles() {
        let mut config = Config::default();
        apply_toggle(&mut config, &Item::MenuStyle);
        assert_eq!(config.menu_style, MenuStyle::Flat);
        apply_toggle(&mut config, &Item::MenuStyle);
        assert_eq!(config.menu_style, MenuStyle::Categorized);
    }
}
