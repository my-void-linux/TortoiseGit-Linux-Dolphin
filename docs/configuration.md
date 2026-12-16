# Configuration Reference

Single source of truth: `~/.config/togit.ai/config.json`
(schema: `~/.config/togit.ai/config.schema.json`, inspectable via
`togit-config schema`).

**First run:** if `config.json` does not exist, it is created from the
built-in defaults (`generate_default_config()`, kept identical to the shipped
live config except home-relative paths — `diff` and `TortoiseGit` are resolved
against the current machine's home directory at creation time) and then read. There is no other config source — no `.path` files, no
environment-variable fallbacks, no hardcoded menu fallbacks. If the file is
invalid, the plugin shows the validation error (notification) and logs it to
`~/.config/togit.ai/logs/error.log`; no menu is rendered until it is fixed.

## toolPaths — open tool registry

`toolPaths` maps arbitrary names to executable paths. Any string key is
allowed; consumers look tools up **by name**. Add, remove, edit, show and test
entries freely — no code change is needed to register a new tool.

Known keys (documented in the schema):

| Key | Purpose |
|-----|---------|
| `diff` | BeyondCompare (`bcompare`) |
| `log` | gitk for "Log (gitk)" |
| `TortoiseGit` | `TortoiseGitProc.exe` (Wine) — used by Revision Graph and Log (tortoise) via `{tool:TortoiseGit}` |
| `tortoisegit` | `tortoiseGitCmd` script — optional; if absent, `togit.ai` rebase uses `git gui rebase` |
| `git` | `git` (default `"git"`) |
| `gitGui` | `git-gui` (default `"git-gui"`) |
| `gitk` | `gitk` (default `"gitk"`) |
| `terminal` | Terminal emulator for the Settings action → TUI (e.g. `kitty`, `konsole`); default `"kitty"`, set your own |

```bash
togit-config get    toolPaths.TortoiseGit          # show one tool
togit-config set    toolPaths.mytool /opt/mytool   # add/update a tool
togit-config test   toolPaths.mytool               # exists + executable (or found in PATH)
togit-config remove toolPaths.mytool               # delete an entry
togit-config show                                    # dump full config JSON
togit-config validate                               # schema check
```

Missing key referenced by an action = hard error naming the key (notification
+ `error.log`). Bare names (no `/`) are resolved via `PATH` at test/run time;
paths are checked for existence + executable bit.

## actionCommands — direct command templates

Actions listed here are executed **directly by the C++ plugin** (no
`togit.ai` wrapper, no `tortoiseGitCmd`):

```json
"actionCommands": {
  "revisiongraph": "wine {tool:TortoiseGit} -command revisiongraph -path {path}",
  "tortoiselog":   "wine {tool:TortoiseGit} -command log -path {path}"
}
```

Placeholders (all shell-quoted before execution):

| Placeholder | Meaning |
|-------------|---------|
| `{tool:<key>}` | `toolPaths.<key>` resolved by name — any key, per-action choice |
| `{path}` | clicked path, converted to a Windows path via `winepath -w` |

Same exe for several actions: reuse the key. Different exe for one action,
config-only:

```json
"toolPaths": { "tortoiselogExe": "/path/to/other.exe" },
"actionCommands": { "tortoiselog": "wine {tool:tortoiselogExe} -command log -path {path}" }
```

Manage with `togit-config set/remove actionCommands.<actionId> "<template>"`.
Output and exit code are captured: non-zero exit or start failure shows a
critical notification with the command and its output tail, and logs the same
to `~/.config/togit.ai/logs/error.log`.

Actions **without** an `actionCommands` entry go through the `togit.ai`
wrapper, which reads its tools from `toolPaths` via the CLI (no fallbacks).

## actions — action catalogue (item names live in JSON)

```json
"actions": [
  { "id": "stash list", "name": "Stash List", "visible": true },
  { "id": "about", "name": "About", "visible": true }
]
```

Single source of truth for action IDs, display names, and visibility: the
TUI Menus/Visibility screens and the Dolphin plugin read all three from
here (icons stay in plugin code). Add/remove/rename entries in JSON — the
TUI picks them up. Every action has a `visible` flag (default `true`).
Configs without an `actions` field get the built-in catalogue (27 actions)
on load. Pre-production note: there is no config migration — an older
`config.json` (e.g. with an `actionVisibility` section) must be erased and
recreated, or edited by hand.

## menuStyle, groupName, menus

- `menuStyle`: `"categorized"` (submenus) or `"flat"`.
- `groupName`: optional wrapper submenu containing grouped actions.
- `menus`: map of group name → action IDs (`categorized` only). Edit with
  `togit-config menus`, `togit-config move <action> <group>`,
  `togit-config ungroup <action>`.
- Hiding an action: set `"visible": false` on its `actions` catalogue
  entry, use the TUI Visibility screen, or
  `togit-config set actions.<id>.visible false` (IDs with spaces work, e.g.
  `togit-config set "actions.stash list.visible" false`). Hiding works in
  both menu styles and also for top-level-only actions.
- **About placement is user-configured** like any other action: if `about`
  is listed in a `menus` group it renders inside that group (categorized
  style); if it is in no group it renders top-level — that absence is the
  shipped default (git and non-git folders, files and folders). Move it with
  `togit-config move about <group>` / `togit-config ungroup about`, edit the
  JSON, or use the Menus screen of `togit-config tui`. In `flat` style groups
  are not rendered, so About stays top-level. Clicking it runs
  `togit.ai about`, which prints a short text and shows the same in a
  kdialog/zenity dialog when available.

Context rules: non-git folders show Init/Clone (+ About); files show
Delete/Add-to-.gitignore instead of folder-only actions; Stash/Branch groups
are folder-only.

## Environment

| Variable | Purpose |
|----------|---------|
| `TOGIT_CMD` | Override `togit.ai` executable location (plugin → wrapper) |
| `QT_PLUGIN_PATH` | Per-user plugin discovery (see installation.md) |
| `LD_LIBRARY_PATH` | Finding `libtogit_config.so` for per-user installs |

## Log locations

| Log | Contents |
|-----|----------|
| `~/.config/togit.ai/logs/error.log` | Every user-visible error (load failures, missing tools, command failures) |
| `~/.local/share/togit.ai/plugin.log` | Plugin click log + wrapper action log |
