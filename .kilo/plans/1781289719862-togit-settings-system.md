# togit.ai Settings System Plan

## Overview
Build a DE-agnostic settings system for togit.ai with:
- **Core**: JSON config + JSON Schema (shared by all frontends)
- **KDE**: Qt dialog (C++ plugin)
- **TUI**: Rust TUI similar to `settings-tui` (ratatui/crossterm)
- **CLI**: Bash wrapper (`togit.ai settings`) for headless use

Config lives at `~/.config/togit.ai/config.json` with schema at `~/.config/togit.ai/config.schema.json`.

---

## 1. JSON Config Schema

### 1.1 Schema Design (`config.schema.json`)
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "togit.ai Configuration",
  "type": "object",
  "additionalProperties": false,
  "required": ["menuStyle", "toolPaths", "actionVisibility", "customCommands"],
  "properties": {
    "version": { "type": "integer", "const": 1 },
    "menuStyle": { "type": "string", "enum": ["flat", "categorized"], "default": "categorized" },
    "toolPaths": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "diff": { "type": ["string", "null"], "description": "Path to BeyondCompare (bcompare)" },
        "log": { "type": ["string", "null"], "description": "Path to gitk" },
        "revisiongraph": { "type": ["string", "null"], "description": "Path to TortoiseGitProc.exe" },
        "tortoisegit": { "type": ["string", "null"], "description": "Path to tortoiseGitCmd script" },
        "git": { "type": ["string", "null"], "description": "Path to git executable", "default": "git" },
        "gitGui": { "type": ["string", "null"], "description": "Path to git-gui", "default": "git-gui" },
        "gitk": { "type": ["string", "null"], "description": "Path to gitk", "default": "gitk" }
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
    }
  }
}
```

### 1.2 Default Config (`config.json`)
```json
{
  "version": 1,
  "menuStyle": "categorized",
  "toolPaths": {
    "diff": null,
    "log": null,
    "revisiongraph": null,
    "tortoisegit": null,
    "git": "git",
    "gitGui": "git-gui",
    "gitk": "gitk"
  },
  "actionVisibility": {
    "init": true, "clone": true, "open": true, "fetch": true,
    "status": true, "log": true, "commit": true, "pull": true,
    "push": true, "diff": true, "repostatus": true, "rebase": true,
    "stashList": true, "stashPush": true, "stashPop": true,
    "stashDrop": true, "stashApply": true, "branch": true,
    "merge": true, "cherrypick": true, "gitignore": true,
    "remove": true, "config": true, "revisiongraph": true,
    "about": true, "settings": true
  },
  "customCommands": []
}
```

---

## 2. Architecture

### 2.1 Shared Library (Rust)
Create a Rust crate `togit-config` that both frontends use:
- **Load/save/validate** config against schema
- **Migration** from old `.path` files
- **Default generation** on first launch
- **Schema validation** using `jsonschema` crate
- **C FFI API** for C++ plugin integration

```
togit-config/
├── Cargo.toml
├── src/
│   ├── lib.rs           # Public API + C FFI exports
│   ├── config.rs        # Config struct + serde
│   ├── schema.rs        # Embedded schema + validation
│   ├── migration.rs     # Migrate from .path files
│   ├── defaults.rs      # Default config generation
│   └── ffi.rs           # C FFI bindings (cbindgen)
├── include/
│   └── togit_config.h   # Generated C header
```

### 2.2 KDE Frontend (C++ Plugin)
- Links to `togit-config` via **C FFI** (shared library `libtogit_config.so`)
- Qt dialog (`QDialog`) with tabs matching schema sections
- Real-time validation against schema
- Embedded in `gitdolphinplugin.so`
- Calls `togit_config_load()`, `togit_config_save()`, `togit_config_validate()` via FFI

### 2.3 TUI Frontend (Rust)
- Binary: `togit-settings-tui`
- Uses `ratatui` + `crossterm` (like `settings-tui`)
- Sidebar categories: General, Tools, Actions, Custom Commands
- Vim-style navigation (hjkl, Enter, Space, Esc)
- Modal dialogs for editing values
- Search (`/`) across all settings

### 2.4 CLI Frontend (Bash)
- `togit.ai settings` - opens TUI if available, else shows current config
- `togit.ai settings get <key>` / `set <key> <value>`
- `togit.ai settings validate` - validates against schema
- `togit.ai settings migrate` - runs migration

---

## 3. Config File Locations

| File | Purpose |
|------|---------|
| `~/.config/togit.ai/config.json` | User config (created on first launch) |
| `~/.config/togit.ai/config.schema.json` | Schema (copied from embedded resource) |
| `/etc/xdg/togit.ai/config.json` | System-wide defaults (optional) |

**Priority**: User config > System config > Built-in defaults

---

## 4. First Launch Behavior

1. Plugin/wrapper starts
2. Check `~/.config/togit.ai/config.json` exists
3. If not:
   - Create `~/.config/togit.ai/`
   - Run migration from old `.path` files
   - Write default `config.json` + `config.schema.json`
4. Load config for menu building

---

## 5. Migration from Old Config

Old files (in `~/.config/togit.ai/`):
- `diff.path` → `toolPaths.diff`
- `log.path` → `toolPaths.log`
- `revisiongraph.path` → `toolPaths.revisiongraph`
- `tortoisegit.path` → `toolPaths.tortoisegit`
- `menu.style` → `menuStyle`

Migration runs once, backs up old files to `.bak`, logs results.

---

## 5b. Schema Version Migration (Future Versions)

Config includes `version` field (currently `1`). On load:

1. Read config `version`
2. If `version < CURRENT_VERSION`:
   - Backup current config to `config.json.v{old}.bak`
   - Run migration chain: `v1→v2→v3...→CURRENT`
   - Each migration is a pure Rust function in `migration.rs`
   - Update `version` field to `CURRENT_VERSION`
   - Save migrated config
3. Validate against current schema
4. Return loaded config

Migration functions:
```rust
// In migration.rs
pub fn migrate_v1_to_v2(config: &mut serde_json::Value) -> anyhow::Result<()> { ... }
pub fn migrate_v2_to_v3(config: &mut serde_json::Value) -> anyhow::Result<()> { ... }
// Chain runner applies all needed migrations
```

**Design**: Embedded in `togit-config`, transparent to user, atomic with backup.

---

## 6. TUI Design (Rust)

### 6.1 Layout (like `settings-tui`)
```
┌─────────────────────────────────────────────────────┐
│ togit.ai Settings                          [?] Help │
├──────────┬──────────────────────────────────────────┤
│ ▸ General│  Menu Style: [categorized ▼]             │
│   Tools  │                                          │
│   Actions│  [ ] Show Init          [ ] Show Clone   │
│   Custom │  [ ] Show Status        [ ] Show Log     │
│          │  ...                                     │
├──────────┴──────────────────────────────────────────┤
│ [Esc] Back  [Enter] Edit  [Space] Toggle  [/] Search│
└─────────────────────────────────────────────────────┘
```

### 6.2 Keybindings
| Key | Action |
|-----|--------|
| `j`/`k` / `↑`/`↓` | Navigate sidebar/items |
| `h`/`l` / `←`/`→` | Switch sidebar ↔ content |
| `Enter` | Edit value / enter submenu |
| `Space` | Toggle boolean |
| `Esc` | Back / cancel dialog |
| `/` | Global search |
| `q` | Quit |
| `?` | Help overlay |

### 6.3 Components
- **Sidebar**: Categories (General, Tools, Actions, Custom Commands)
- **Content**: Form fields per category (dropdown, toggles, text inputs)
- **Modals**: Confirm dialogs, text input, dropdown selection
- **Search**: Fuzzy search across all setting names/descriptions
- **Help**: Overlay showing keybindings

### 6.4 Dependencies
```toml
[dependencies]
ratatui = "0.28"
crossterm = "0.28"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
jsonschema = "0.20"
dirs = "5.0"
anyhow = "1.0"
clap = { version = "4.5", features = ["derive"] }
```

---

## 7. C++ Plugin Integration

### 7.1 Config Loading
- On startup, call `togit_config_load()` via C FFI from `libtogit_config.so`
- Cache config in memory (struct mirroring JSON)
- Rebuild menu on config change (watch file or `SIGHUP`)

### 7.2 Settings Action
- Add "Settings" action to **all contexts** (git repo, non-git dir, files)
- Opens Qt dialog (preferred) or falls back to TUI/CLI

### 7.3 Menu Building
- Read `menuStyle` from config
- Filter actions by `actionVisibility`
- Include `customCommands` based on context

### 7.4 FFI Integration Details
- Build `togit-config` as `cdylib` → `libtogit_config.so`
- Generate C header with `cbindgen`
- C++ links dynamically: `target_link_libraries(gitdolphinplugin togit_config)`
- FFI functions:
  - `togit_config_load(path: *const c_char) -> ConfigHandle`
  - `togit_config_get_menu_style(handle: ConfigHandle) -> c_int` (0=flat, 1=categorized)
  - `togit_config_get_tool_path(handle: ConfigHandle, tool: c_int) -> *const c_char`
  - `togit_config_is_action_visible(handle: ConfigHandle, action: c_int) -> bool`
  - `togit_config_get_custom_commands(handle: ConfigHandle) -> CustomCommandArray`
  - `togit_config_save(handle: ConfigHandle, path: *const c_char) -> c_int`
  - `togit_config_validate(json: *const c_char) -> c_int`
  - `togit_config_free(handle: ConfigHandle)`

---

## 8. Validation & Error Handling

| Layer | Validation |
|-------|------------|
| Schema | `jsonschema` validates JSON structure |
| Config Library | Semantic validation (paths exist, commands valid) |
| Qt Dialog | Real-time field validation, disable OK if invalid |
| TUI | Inline error messages, prevent saving invalid |
| CLI | Exit codes: 0=ok, 1=invalid config, 2=schema error |

---

## 9. Tasks

### Phase 1: Core Config Library (Rust)
- [ ] Create `togit-config` crate with schema validation
- [ ] Implement config structs with serde
- [ ] Embed schema as `&str` constant
- [ ] Implement migration from `.path` files
- [ ] Implement default config generation
- [ ] Add CLI: `togit-config validate|get|set|migrate`
- [ ] **Add C FFI layer** (`cbindgen` + `cdylib` build)
- [ ] **Generate C header** (`include/togit_config.h`)
- [ ] **Build shared library** (`libtogit_config.so`)

### Phase 2: TUI Frontend (Rust)
- [ ] Create `togit-settings-tui` binary
- [ ] Implement sidebar + content layout
- [ ] Implement form widgets per schema type
- [ ] Add search functionality
- [ ] Add help overlay
- [ ] Integrate with `togit-config` library (direct Rust API)
- [ ] **Build static binary** (musl target: `x86_64-unknown-linux-musl`)
- [ ] **GitHub Actions workflow** for releases (build + upload static binary)
- [ ] **Cargo install** support (publish to crates.io)
- [ ] **Distro packages** (AUR PKGBUILD, Debian control, Fedora spec, Nix flake) — later
- [ ] **AppImage** build (using `cargo-appimage`) — later

### Phase 3: KDE Plugin (C++)
- [ ] Add `togit-config` as CMake dependency (find_library for `libtogit_config.so`)
- [ ] Add config loading to `GitDolphinPlugin` constructor via FFI
- [ ] Build menu dynamically from config
- [ ] Add "Settings" action to all contexts
- [ ] Implement Qt settings dialog
- [ ] Connect dialog to config library via FFI (save/validate)

### Phase 4: Bash Wrapper Integration
- [ ] Update `togit.ai settings` to launch TUI
- [ ] Add `get`/`set`/`validate`/`migrate` subcommands
- [ ] Read tool paths from JSON config
- [ ] Deprecate old `.path` file reading

### Phase 5: Testing & Polish
- [ ] Test migration from existing configs
- [ ] Test all three frontends with same config
- [ ] Validate schema catches errors
- [ ] Document config format in readme

---

## 10. Open Questions

1. ~~**C FFI vs CLI for C++ plugin**: Should C++ call Rust library via C FFI (faster, tighter coupling) or spawn `togit-config` CLI (simpler, decoupled)?
   - **Recommendation**: CLI for simplicity, FFI later if needed~~
   - **RESOLVED**: **C FFI** - Rust crate builds as `cdylib` (`libtogit_config.so`), C++ links dynamically via generated C header.

2. ~~**Schema versioning**: How to handle schema migrations in future?
   - **Recommendation**: `version` field in config, migration functions per version~~
   - **RESOLVED**: **On-load auto-migration** with backup (`.bak`), embedded migration functions in `togit-config`, pure Rust functions per version, chain runner applies all needed.

3. ~~**Custom commands execution**: Run via shell? Validate commands?
   - **Recommendation**: Run via `sh -c`, user responsibility, log command~~
   - **RESOLVED**: **Simplest possible** — `sh -c "command"` with basic `{path}` replacement (no escaping for now). User owns the command string. Log full command. Can be changed later.

4. ~~**TUI distribution**: Cargo install? AppImage? System package?
   - **Recommendation**: Cargo + distro packages, static binary~~
   - **RESOLVED**: **All methods planned**, Phase 1 = **Static binary + GitHub Releases** only. Cargo install, distro packages (AUR/Debian/Fedora/Nix), AppImage added later.

---

## 11. Risks

| Risk | Mitigation |
|------|------------|
| Schema drift between frontends | Single source of truth: embedded schema in `togit-config` |
| Migration breaks existing setups | Backup old files, dry-run mode, extensive tests |
| TUI doesn't work in all terminals | Test in alacritty, kitty, gnome-terminal, konsole, tty |
| Config file permissions | Use `dirs` crate for correct XDG paths, 0600 perms |

---

## 12. Validation Plan

1. **Unit tests**: `togit-config` schema validation, migration, defaults
2. **Integration tests**: All three frontends read/write same config
3. **Manual testing**: 
   - Fresh install (no config) → defaults created
   - Existing install (old `.path` files) → migrated
   - Invalid config → rejected with clear error
   - TUI navigation, search, edit, save
   - Qt dialog edit, validate, save
   - Menu reflects config changes