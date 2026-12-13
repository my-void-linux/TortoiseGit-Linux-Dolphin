# Plan: Config-driven tool registry, generic {tool:<key>} templates, About everywhere

## Diagnosed root causes (verified against code/config)

1. **About missing today:** `~/.config/togit.ai/config.json:9` renames `tortoisegit` →
   `DEL_LATER_tortoisegit`. Schema has `toolPaths.additionalProperties: false`
   (`togit-config/src/schema.rs:20`), so `load_config()` validation fails
   (`migration.rs:166`), FFI load returns null, and the C++ plugin silently falls back
   to hardcoded menus (`loadConfig` only `qWarning`s). The hardcoded fallback
   `addSettingsActions()` has no About at all. In the config-driven path About *is*
   present (`menus.Settings`, visibility true) but is never reached.
2. **About absent in non-git folders:** in both styles About sits inside
   `if (m_hasGit)` (`gitdolphinplugin.cpp:436` flat, categorized loop :306).
3. **Hardwired tool:** `gitdolphinplugin.cpp:463` special-cases
   `revisiongraph|tortoiselog` → `getToolPath(2)`, with an unconditional
   empty-check at :471. Only caller of the int-indexed FFI in the whole plugin.
4. **Closed toolPaths registry (docs say so):** schema fixes 7 keys with
   `additionalProperties:false`; Rust `ToolPaths` struct + `Tool` enum + FFI
   indices 0–6 are closed sets; CLI `set` hardcodes match arms and bails on
   unknown keys (`cli.rs:231`, `migration.rs:61`). `MENU_CONFIG.md:11` documents
   CLI as scalar-only. This contradicts the requirement: toolPaths must be a
   free-form registry editable via JSON/CLI (add/remove/show/edit/test) without
   plugin code caring.
5. **`.path` files are not needed** — legacy pre-JSON config, kept alive only by
   fallbacks: Rust migration (`migration.rs:9-20`, runs only when config.json is
   absent), `install.sh:123` copy block, `togit.ai:131-137` read fallback, env-var
   fallback (`togit.ai:139-144`), and docs (`readme.md:108-112` table,
   `KIO_PLUGIN_GUIDE.md:292-327`). Caveat found live: config.json
   `toolPaths.diff=/usr/bin/bcompare` **does not exist** on this machine; the
   working `~/.local/bin/bcompare` exists only in `diff.path`. Reconcile that
   value into config.json before deleting, or Diff breaks.
6. **Fallback inventory if config.json is missing/invalid:**
   - Rust `load_config()`: missing file → migrate `.path` files or defaults,
     save, read (creation is desired; `.path` migration source is not).
   - C++ `loadConfig()`: null handle → `m_menuStyle=1` + hardcoded menus
     (`:102-108`, fallback branch `:373`); `isActionVisible` defaults true (:132).
   - `togit.ai get_tool_path()`: CLI (errors swallowed by `|| true`) → `.path`
     file → `TOGIT_<TOOL>_CONFIG` env var; then `run_gitk`/`run_git_gui`/
     `run_bcompare` fall back to `command -v gitk|git-gui|bcompare` (:153,:165,:187).
   Required behavior instead: create config.json on first run / when missing,
   then read only from there; any failure is a hard, visible error.

## Target design

- `toolPaths` is an open `map<string,string>` registry. Known keys stay
  documented in schema `properties`, but `additionalProperties` accepts any
  string key. Built-in defaults only for `git`/`gitGui`/`gitk`.
- Templates reference tools by name: `{tool:<key>}` (shell-quoted at
  substitution, like `{path}`). Same key shared by several actions, or a
  different key per action — both are pure JSON edits. Old `{toolPath}` syntax
  is removed (only two templates exist, both migrated).
- Missing/empty referenced key → hard error naming action + key + config path,
  via existing `showError()` (notify + `~/.config/togit.ai/logs/error.log`).
  No error if the template references no tool.
- About: always top-level in the togit.ai menu (git and non-git, file and
  folder), respecting `actionVisibility.about`. Matches the schema's existing
  groupName note ("all actions except 'about'", `schema.rs:17`). Removed from
  `menus.Settings` (defaults + live config).
- Config load failure: no silent fallback menu. Plugin surfaces the FFI error
  text via `showError()` and returns no actions until config is fixed
  (per instructions.md: hard failures, no silent failures).

## Suggested JSON (changed sections)

```json
"toolPaths": {
  "revisiongraph": "/home/void/.wine/drive_c/Program Files/TortoiseGit/bin/TortoiseGitProc.exe",
  "tortoisegit": "/home/void/Projects/TortoiseGitLinux/usr/bin/tortoiseGitCmd",
  "git": "git", "gitGui": "git-gui", "gitk": "gitk",
  "diff": "/home/void/.local/bin/bcompare", "log": "/usr/bin/gitk"
},
"actionCommands": {
  "revisiongraph": "wine {tool:revisiongraph} -command revisiongraph -path {path}",
  "tortoiselog": "wine {tool:revisiongraph} -command log -path {path}"
}
```
Different exe for tortoiselog only, later, config-only:
`toolPaths.tortoiselogExe` + `"tortoiselog": "wine {tool:tortoiselogExe} -command log -path {path}"`.

## Steps

### 1. Rust config library (`togit-config/`)
- `config.rs`: `ToolPaths` struct → `HashMap<String,String>` (defaults:
  git/gitGui/gitk only); replace field accesses with map get/insert;
  `get_tool_path_by_name(&str)`.
- `schema.rs`: `toolPaths.additionalProperties: {type:[string,null]}` (keep
  `properties` docs for known keys); update `actionCommands` description to
  `{tool:<key>}` + `{path}` syntax.
- `ffi.rs` + `togit_config.h` (both copies): add
  `togit_config_get_tool_path_by_name(handle, key)`; add last-error accessor
  (e.g. thread-local set by load) so C++ can surface validation text; remove
  int-indexed `togit_config_get_tool_path` (sole caller is the line being deleted).
- `cli.rs`: `get/set toolPaths.<any>` generic (set = add/update); add
  `remove toolPaths.<key>` (and symmetric `actionCommands.<key>` — both are
  maps already); add `test toolPaths.<key>` verifying the path exists and is
  executable, hard-failing with the key name otherwise.
- `migration.rs`: delete `.path` migration entirely (`migrate_from_old_config`,
  `set_nested_field`); `load_config()` missing-file branch becomes: write
  generated defaults to config.json, then read it back. Keep version migration
  (`migrate_config_version`) and schema validation.
- `cli.rs`: remove the "Run migration from old .path files" subcommand.
- `defaults.rs`: templates use `{tool:revisiongraph}`; menus.Settings drops `"about"`.

### 2. C++ plugin (`gitdolphinplugin.cpp`)
- Delete `getToolPath(int)` and the `revisiongraph|tortoiselog` special-case.
- Template execution: replace every `{tool:<key>}` via `QRegularExpression`
  using `togit_config_get_tool_path_by_name`; shell-quote each value; missing
  key → `showError("<action>: toolPaths.<key> not configured (config: ~/.config/togit.ai/config.json)")` and abort. Keep `{path}` handling.
- About: single top-level `addAction(mainMenu, "About", "about", ...)` for all
  branches (categorized config-driven, flat; git/non-git/file/dir); delete the
  flat-branch copy inside `if(m_hasGit)`. Fix `addAction` visibility check to
  key on the action ID (`cmd`), not the display name (currently lookup by
  capitalized name silently defaults true).
- Load failure: if config handle is null, `showError("Failed to load config: <ffi error>")`
  and return empty action list (remove categorized hardcoded-fallback branch).

### 3. Wrapper + installer fallback removal (`usr/bin/togit.ai`, `install.sh`)
- `togit.ai get_tool_path()`: delete `.path`-file and env-var fallbacks; stop
  swallowing CLI errors (`|| true`) — empty result or CLI failure →
  `show_error("toolPaths.<tool> not configured in ~/.config/togit.ai/config.json")`.
  (First run still works: CLI load creates config.json before returning.)
- `run_gitk`/`run_git_gui`/`run_bcompare`: delete `command -v …` alternative-tool
  branches; configured path missing/non-executable → existing `show_error` hard fail.
- `install.sh`: delete the `.path`/`menu.style` copy block (:123-128).
- Out-of-scope note: `open` action's dolphin→nautilus→thunar chain and `git
  difftool` fallback (:209-213,:274) are alternative-tool choices unrelated to
  config source; leave them (flag to user, not silently changed).

### 4. Delete `.path` files
- Repo root: `git rm diff.path log.path revisiongraph.path tortoisegit.path menu.style`
  (also resolves the open TODO.md:16 item).
- Live `~/.config/togit.ai/`: after step 5 reconciliation + `validate` passes,
  delete `*.path` + `menu.style` (the `DEL/` folder contents are the user's own
  staging area — leave untouched).

### 5. Live config (`~/.config/togit.ai/config.json`)
- Rename `DEL_LATER_tortoisegit` back to `tortoisegit` (value unchanged; it is
  still consumed by `togit.ai` rebase).
- Reconcile `toolPaths.diff`: `/usr/bin/bcompare` (config.json, nonexistent) →
  `/home/void/.local/bin/bcompare` (the working value from `diff.path`).
- Update both templates to `{tool:revisiongraph}`; remove `"about"` from `menus.Settings`.
- `togit-config validate` passes; `togit-config test toolPaths.diff` passes.

### 6. Docs folder (`docs/`)
Create `docs/` as the single documentation home; everything in this plan must
be documented there:
- `docs/README.md` — index, links, config/log file locations.
- `docs/configuration.md` — complete config.json reference: open `toolPaths`
  registry (the tool documentation), `{tool:<key>}`/`{path}` syntax,
  `actionCommands`, `menus`, `actionVisibility`, `groupName`, About rule,
  CLI get/set/remove/test, first-run creation, error-log location. Absorbs
  `MENU_CONFIG.md` (delete root file) and the config tables in `readme.md`.
- `docs/architecture.md` — Dolphin → plugin → (template direct | `togit.ai`)
  routing, error surfacing/logging, no-fallback rules. Absorbs the still-true
  parts of `KIO_PLUGIN_GUIDE.md`; delete root guide (its `.path` sections are
  superseded by configuration.md).
- `docs/installation.md` — install.sh scopes, env vars
  (`QT_PLUGIN_PATH`/`LD_LIBRARY_PATH`), Dolphin restart, post-install checks
  and required `toolPaths` settings on a fresh machine (e.g. revisiongraph exe).
- `docs/development.md` — build (Rust + C++), test matrix from Verification
  below, project rules (link `instructions.md`), TODO list absorbed from `TODO.md`.
- Root `readme.md` stays as the short landing page (intro + links into `docs/`);
  remove its `.path` config table/troubleshooting rows pointing at `.path`.
- Keep at root (tooling/protocol requires): `AGENTS.md`, `TASK.md`,
  `instructions.md`. Historical plans stay in `.kilo/plans/` (not project docs).

## Verification
1. `cargo test` + build; build plugin; install user-only (lib, CLI, `.so`); restart Dolphin.
2. Git folder: About top-level, click works; Revision Graph + Log (tortoise) still launch.
3. Non-git folder + file outside repo: About visible and clickable; Init/Clone unchanged.
4. Tool switch: add `toolPaths.tortoiselogExe` = same exe, point template at it → Log (tortoise) works; remove key → click shows error naming `tortoiselogExe` in notification + `error.log`; restore template.
5. Registry: `togit-config set/get/remove/test toolPaths.mytool` round-trip; `validate` passes with arbitrary keys.
6. Broken config: add unknown top-level key → no menu, notification shows validation error, entry in `~/.config/togit.ai/logs/error.log`; fix config → menu returns.
7. First-run creation: move config.json + all `.path` files aside → launch Dolphin/`togit-config get` creates a fresh config.json from defaults (no `.path` reads anywhere); restore live config after.
8. `.path` independence: with live `.path` files gone, Diff (bcompare), Log (gitk), and rebase still resolve purely from config.json; unset `toolPaths.log` → Log (gitk) hard-errors naming the key (no `command -v` fallback).
9. Commit + push only after user confirms 2–8 (per instructions.md approval rule).

## Out of scope / unchanged
- `togit.ai` routing beyond `get_tool_path` fallbacks (step 3); rebase's
  `tortoisegit` key semantics unchanged.
- `open` file-manager chain and `git difftool` fallback in `togit.ai` (noted above).
- Top-level schema `additionalProperties:false` stays (unknown sections still invalid).
- Visibility toggles for individual new tool keys — key presence/absence is the toggle.
- Fresh-machine defaults do not guess machine-specific paths (e.g. the Wine
  TortoiseGitProc.exe location): first run creates config.json, user sets
  `toolPaths.revisiongraph` once via CLI/JSON (documented in installation.md).
