# Installation

## Quick install

```bash
./install.sh        # prompts: 1 = user-only (recommended), 2 = system-wide (sudo)
./uninstall.sh
```

User-only installs to `~/.local/lib/qt6/plugins/kf6/kfileitemaction/`,
`~/.local/bin/`, `~/.local/lib/`, config in `~/.config/togit.ai/`.
System-wide installs to `/usr/lib/qt6/plugins/kf6/kfileitemaction/`,
`/usr/bin/`, `/usr/lib64/`, config in `~/.config/togit.ai/` (per-user).

The installer builds `togit-config` (cargo) and the C++ plugin (cmake), runs
`togit-config init` only if `config.json` is missing, and refreshes the KDE
service cache (`kbuildsycoca6`). Restart Dolphin afterwards
(`pkill dolphin && dolphin &`).

## Per-user environment (Dolphin must see the plugin)

Qt only finds per-user plugins when `QT_PLUGIN_PATH` includes
`~/.local/lib/qt6/plugins`. Add to `~/.config/plasma-workspace/env/qt-plugin-path.sh`
so GUI sessions inherit it:

```sh
#!/bin/sh
export QT_PLUGIN_PATH="$HOME/.local/lib/qt6/plugins:$QT_PLUGIN_PATH"
export LD_LIBRARY_PATH="$HOME/.local/lib:$LD_LIBRARY_PATH"
```

Logout/login (or restart Plasma session) for GUI apps to pick this up.
Verify in a shell: `echo $QT_PLUGIN_PATH`, then launch `dolphin` from that
shell during testing.

## Manual install (equivalent steps)

```bash
# Rust config library + CLI
cd togit-config && cargo build --release
cp target/release/libtogit_config.so ~/.local/lib/
cp target/release/togit-config ~/.local/bin/

# C++ plugin (needs the lib + header in lib/.../c++/togit-config/)
cd ../lib/qt6/plugins/kf6/kio/c++ && mkdir -p build && cd build
cmake .. && make -j4
cp gitdolphinplugin.so ~/.local/lib/qt6/plugins/kf6/kfileitemaction/
cp ../gitdolphinplugin.json ~/.local/lib/qt6/plugins/kf6/kfileitemaction/

# Wrapper
cp ../../../../usr/bin/togit.ai ~/.local/bin/togit.ai && chmod +x ~/.local/bin/togit.ai
cp ../../../../usr/bin/tortoiseGitCmd ~/.local/bin/tortoiseGitCmd && chmod +x ~/.local/bin/tortoiseGitCmd

kbuildsycoca6
```

Set `TOGIT_CMD` only if `togit.ai` lives somewhere non-standard (the plugin
adds `~/.local/bin` usage via PATH from the wrapper itself; see
configuration.md).

## Dependencies

Essential: `git`. GUI tools: `git-gui`, `gitk`, `kdialog` or `zenity`
(dialogs; errors also use `notify-send`). Diff: BeyondCompare.
Optional TortoiseGit-via-Wine: `wine` + TortoiseGit installed in a Wine prefix.

## Required settings on a fresh machine

Defaults ship with paths resolved against the machine's home directory
(`<home>/.wine/.../TortoiseGitProc.exe`, `<home>/.local/bin/bcompare`), the
built-in `actions` catalogue (IDs + display names), and
`toolPaths.terminal` = `"kitty"` (change it to your terminal; the Settings
action opens the TUI in it). On a different machine, point the
machine-specific tools at real executables (see configuration.md):

```bash
togit-config set toolPaths.TortoiseGit "<wineprefix>/drive_c/Program Files/TortoiseGit/bin/TortoiseGitProc.exe"
togit-config set toolPaths.diff          "<path-to-bcompare>"
togit-config set toolPaths.log           "/usr/bin/gitk"
# optional — only if you want TortoiseGit rebase via tortoiseGitCmd:
# togit-config set toolPaths.tortoisegit "<repo>/usr/bin/tortoiseGitCmd"
togit-config test toolPaths.TortoiseGit   # repeat per key
togit-config validate
```

Or edit interactively: `togit-config tui` (also the default with no
subcommand; requires a terminal — Dolphin's Settings action opens it in
`toolPaths.terminal`). Keys: `↑/↓` move, `Tab` pane, `Enter` edit/toggle, `s` save,
`q` quit, `?` help. The Menus screen edits each action's group (empty =
top-level), including `about`.

## Post-install checks

```bash
git --version
git config --get credential.helper
togit-config validate
togit-config test toolPaths.git
ls -l ~/.config/togit.ai/config.json   # created on first run if it was missing
```

## Troubleshooting

| Symptom | Fix |
|---------|-----|
| Menu missing entirely | `QT_PLUGIN_PATH` set for the session? `kbuildsycoca6` run? Dolphin restarted? Check `~/.config/togit.ai/logs/error.log` |
| Menu present, click does nothing visible | Check notification + `error.log` (failures are surfaced, never silent); check `~/.local/share/togit.ai/plugin.log` |
| Config errors | `togit-config validate` prints the failing key/path |
| Dialogs don't show | Install `kdialog` or `zenity` (errors still logged) |
| `git-gui`/`gitk` not found | Install packages and/or fix `toolPaths.gitGui` / `toolPaths.log` |
