# TortoiseGit Linux Integration

TortoiseGit-style Git integration for KDE Dolphin on Linux: a native C++
KIO context-menu plugin (`togit.ai`) backed by the `togit-config` Rust
configuration library, with optional TortoiseGit-via-Wine actions
(Revision Graph, Log) executed directly from config-driven command templates.

## Documentation

All documentation lives in [`docs/`](docs/README.md):

- [Configuration](docs/configuration.md) — `config.json` reference,
  `toolPaths` registry, command templates, CLI
- [Architecture](docs/architecture.md) — execution chain, error handling
- [Installation](docs/installation.md) — install, environment, first-run setup
- [Development](docs/development.md) — build, test matrix, TODO

Config: `~/.config/togit.ai/config.json` (created on first run).
Errors: `~/.config/togit.ai/logs/error.log`.

## Quick start

```bash
./install.sh   # user-only recommended; then restart Dolphin
togit-config set toolPaths.revisiongraph "<wineprefix>/drive_c/Program Files/TortoiseGit/bin/TortoiseGitProc.exe"
togit-config validate
```

## Links & Resources

* [TortoiseGit Automation Commands](https://tortoisegit.org/docs/tortoisegit/tgit-automation.html)
* [Dolphin Service Menu Documentation](https://develop.kde.org/docs/apps/dolphin/service-menus/)

## License

Separate implementation integrating with TortoiseGit; TortoiseGit itself is
licensed under GPL-2.0-or-later.
