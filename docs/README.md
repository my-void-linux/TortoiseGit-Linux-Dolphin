# togit.ai Documentation

Index of all project documentation. Configuration reference is
[configuration.md](configuration.md); start there for config questions.

| File | Contents |
|------|----------|
| [configuration.md](configuration.md) | `config.json` complete reference: `toolPaths` registry, `actionCommands` templates, menus, visibility, CLI (`get/set/remove/test`), file locations, first-run creation, error log |
| [architecture.md](architecture.md) | How the pieces fit: Dolphin → C++ KIO plugin → (direct template execution \| `togit.ai` wrapper) → tools; error surfacing; no-fallback rules |
| [installation.md](installation.md) | Install script (user/system), environment variables, Dolphin restart, required fresh-install settings, dependencies |
| [development.md](development.md) | Build commands (Rust + C++), test matrix, TODO list, plugin development notes |

Project rules live in [`../instructions.md`](../instructions.md) and
[`../AGENTS.md`](../AGENTS.md) (both stay at repo root). Historical plans are in
`../.kilo/plans/`.

Key file locations:

| File | Location |
|------|----------|
| Config | `~/.config/togit.ai/config.json` (created on first run if missing) |
| Error log | `~/.config/togit.ai/logs/error.log` |
| Plugin click/debug log | `~/.local/share/togit.ai/plugin.log` |
