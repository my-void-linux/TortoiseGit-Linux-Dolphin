# Config-Driven Menu System

## Overview

The togit.ai Dolphin context menu is fully configurable via `~/.config/togit.ai/config.json`.
The goal: users can rearrange, move, add, or remove menu actions and groups without recompiling.

## Current State

- Menu structure (which actions belong to Repository/Stash/Branch/Settings) is hardcoded in C++ (`gitdolphinplugin.cpp`).
- Config controls: `menuStyle` (flat/categorized), `groupName` (wrapper submenu), `actionVisibility` (show/hide), `toolPaths`.
- `togit-config` CLI supports get/set for scalar values but not menu restructuring.

## Agreed Design

### JSON Schema Addition

Add a `menus` object to config.json mapping group names to arrays of action IDs:

```json
{
  "menus": {
    "Repository": ["open", "fetch", "status", "log", "commit", "pull", "push", "diff", "rebase", "revisiongraph", "config"],
    "Stash": ["stash list", "stash push", "stash pop", "stash drop", "stash apply"],
    "Branch": ["branch", "merge", "cherrypick"],
    "Settings": ["gitignore", "remove", "settings", "about"]
  }
}
```

Actions not in any group appear at top level. Non-git folders always show only `init` and `clone` flat.

### togit-config CLI Commands

- `togit-config menus` — list all groups and their actions
- `togit-config move <action> <group>` — move an action to a group (creates group if needed)
- `togit-config ungroup <action>` — move an action to top level
- `togit-config group add <name>` — create empty group
- `togit-config group remove <name>` — remove group, ungroup its actions

### C++ Plugin Changes

- Replace hardcoded `addRepositoryActions`/`addStashActions`/etc. with dynamic menu builder.
- Read `menus` from config at load time.
- Build submenus based on config-defined groups.
- Fallback to built-in defaults if `menus` is missing or invalid.

### TUI Frontend

- Not yet implemented. Planned as Rust TUI (ratatui) in `togit-config` crate.
- Will provide interactive menu editor: view groups, move actions via keyboard.
- Phase 1: static binary + GitHub Releases.

## TUI Status

**Not started.** No code exists yet. Planned location: `togit-config/src/tui/` or separate crate.
Planned: ratatui-based interactive menu editor with keyboard navigation.

## Non-Goals (for now)

- Custom user-defined commands (only reorder existing actions).
- Icon customization per action.
- Nested submenus beyond one level.

## CLI Reference

| Command | Description |
|---------|-------------|
| `togit-config menus` | List all groups and their actions |
| `togit-config move <action> <group>` | Move action to a group (creates group if needed) |
| `togit-config ungroup <action>` | Remove action from all groups (move to top level) |
| `togit-config get <key>` | Get any config value |
| `togit-config set <key> <value>` | Set any config value |
| `togit-config show` | Show full config as JSON |
