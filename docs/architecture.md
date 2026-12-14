# Architecture

## Execution chain

```
Dolphin context menu
  → C++ KIO plugin (KAbstractFileItemActionPlugin, gitdolphinplugin.cpp)
      ├─ action has actionCommands template?
      │     → plugin resolves {tool:<key>} + {path}, runs via captured QProcess (sh -c)
      │         → e.g. wine TortoiseGitProc.exe -command revisiongraph -path <winpath>
      └─ otherwise → togit.ai (bash wrapper, usr/bin/togit.ai)
            → native git / git-gui / gitk / bcompare / tortoiseGitCmd (rebase)
```

- **C++ plugin** (`lib/qt6/plugins/kf6/kio/c++/gitdolphinplugin.cpp`): builds
  the menu from `config.json` (via the `togit-config` Rust FFI library),
  detects git-repo context, executes template actions directly, delegates
  everything else to `togit.ai`.
- **togit-config** (`togit-config/`): Rust library + CLI owning
  `~/.config/togit.ai/config.json` — schema validation, defaults, get/set/
  remove/test, menu editing, FFI for the plugin.
- **togit.ai wrapper** (`usr/bin/togit.ai`): all non-template actions; reads
  tools from `toolPaths` through the CLI only.
- **tortoiseGitCmd** (`usr/bin/tortoiseGitCmd`): legacy script, now only used
  by wrapper `rebase` (TortoiseGit rebase first, git-gui fallback).

## Plugin facts (KF6 / Plasma 6)

- Plugin type: `KFileItemAction/Plugin` (see `gitdolphinplugin.json`
  `X-KDE-ServiceTypes`); `MimeTypes: inode/directory` (files are handled via
  the same plugin entry — keep metadata and `actions()` guards in sync).
- Build: CMake + `find_package(Qt6 … KF6FileMetaData/KF6KIO)`,
  `kplugin_add_module`, `KPluginFactory` registration with a `.json` metadata
  file carrying `"X-KDE-ParentApp": "org.kde.dolphin"`.
- The plugin instance loads config once (constructor). A load failure is
  immediately surfaced (notification + error log) and `actions()` returns
  nothing — there is intentionally **no fallback menu** and no `.path`-file,
  env-var, or default-tool fallback anywhere in the chain.

## Error handling (hard failures only)

Per `../instructions.md`: no fallbacks, no silent failures.

- Config missing → created from defaults on first run, then read.
- Config invalid → notification with the validation message + entry in
  `~/.config/togit.ai/logs/error.log`; no menu.
- Template references a missing `toolPaths.<key>` → notification naming the
  key + config path; action aborted.
- Template command exits non-zero / fails to start → notification with exit
  code, final command, and output tail; logged to `error.log`.
- Wrapper tool missing/not executable → `show_error` naming the
  `toolPaths.<key>` to set.

Known retained exception: `rebase` tries TortoiseGit (via the optional
`tortoisegit` key; the current shipped config does not set it, so rebase uses
`git gui rebase`); `open` tries dolphin/nautilus/thunar.
