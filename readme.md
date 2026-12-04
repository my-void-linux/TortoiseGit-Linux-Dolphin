# TortoiseGit Linux Integration

Professional Documentation: Integrating TortoiseGit with KDE Plasma

---

## Links & Resources

* [TortoiseGit Automation Commands](https://tortoisegit.org/docs/tortoisegit/tgit-automation.html)
* [Dolphin Service Menu Documentation](https://develop.kde.org/docs/apps/dolphin/service-menus/)
* [Create a Man Page (Guide)](https://www.cyberciti.biz/faq/linux-unix-creating-a-manpage/)
* [TortoiseGit Issue Tracker (Issue #3595)](https://gitlab.com/tortoisegit/tortoisegit/-/issues/3595)

---

## Integration Guide: togit.ai KIO Plugin (KF6/Plasma 6)

This project provides a native KDE Dolphin context menu plugin (`togit.ai`) for Git operations that mimics TortoiseGit functionality on Linux. It uses a C++ KIO plugin (`KAbstractFileItemActionPlugin`) with a Bash wrapper script.

### Architecture

- **C++ Plugin**: `lib/qt6/plugins/kf6/kio/c++/gitdolphinplugin.cpp` - Dynamic context menu based on Git repository state
- **Bash Wrapper**: `usr/bin/togit.ai` - Delegates to native git, git-gui, gitk, BeyondCompare, optional TortoiseGit via Wine
- **Config**: `~/.config/togit.ai/` - Tool paths and menu style

### Key Features

- Dynamic menu: shows different actions based on whether you're in a Git repo, at repo root, or on a file vs folder
- Two menu styles: "flat" (all actions) or "categorized" (Repository/Stash/Branch/Settings submenus)
- Native Git commands (no Wine required for basic operations)
- Optional TortoiseGit integration for revision graph and interactive rebase
- BeyondCompare for file diffs

---

## Installation

### Using the Install Script

```bash
./install.sh
```

The script will prompt you to choose between:
- **User-only installation** (recommended): Installs to `~/.local/lib/qt6/plugins/kf6/kfileitemaction/`, `~/.local/bin/`, and `~/.config/togit.ai/`
- **System-wide installation**: Installs to `/usr/lib/qt6/plugins/kf6/kfileitemaction/`, `/usr/bin/`, and `/etc/xdg/togit.ai/` (requires sudo)

### Manual Installation

1. **Build the C++ plugin**:
   ```bash
   cd lib/qt6/plugins/kf6/kio/c++
   mkdir -p build && cd build
   cmake ..
   make -j4
   ```

2. **Install plugin** (user-only):
   ```bash
   mkdir -p ~/.local/lib/qt6/plugins/kf6/kfileitemaction
   cp build/gitdolphinplugin.so ~/.local/lib/qt6/plugins/kf6/kfileitemaction/
   cp ../gitdolphinplugin.json ~/.local/lib/qt6/plugins/kf6/kfileitemaction/
   export QT_PLUGIN_PATH=~/.local/lib/qt6/plugins:$QT_PLUGIN_PATH
   ```

   **System-wide** (requires sudo):
   ```bash
   sudo cp build/gitdolphinplugin.so /usr/lib/qt6/plugins/kf6/kfileitemaction/
   sudo cp ../gitdolphinplugin.json /usr/lib/qt6/plugins/kf6/kfileitemaction/
   ```

3. **Install togit.ai wrapper**:
   ```bash
   # User-only
   mkdir -p ~/.local/bin
   cp /home/void/Projects/TortoiseGitLinux/usr/bin/togit.ai ~/.local/bin/togit.ai
   chmod +x ~/.local/bin/togit.ai

   # System-wide
   sudo cp /home/void/Projects/TortoiseGitLinux/usr/bin/togit.ai /usr/bin/togit.ai
   sudo chmod +x /usr/bin/togit.ai
   ```

4. **Refresh plugin cache and restart Dolphin**:
   ```bash
   kbuildsycoca6
   pkill dolphin && dolphin &
   ```

### Uninstallation

```bash
./uninstall.sh
```

---

## Configuration

Create config directory and files:

```bash
mkdir -p ~/.config/togit.ai
```

| Config File | Purpose | Example |
|-------------|---------|---------|
| `menu.style` | "flat" or "categorized" | `echo "categorized" > ~/.config/togit.ai/menu.style` |
| `diff.path` | Path to BeyondCompare (bcompare) | `echo "/usr/bin/bcompare" > ~/.config/togit.ai/diff.path` |
| `log.path` | Path to gitk | `echo "/usr/bin/gitk" > ~/.config/togit.ai/log.path` |
| `revisiongraph.path` | Path to TortoiseGitProc.exe | `echo "/home/user/.wine/drive_c/Program Files/TortoiseGit/bin/TortoiseGitProc.exe" > ~/.config/togit.ai/revisiongraph.path` |
| `tortoisegit.path` | Path to tortoiseGitCmd script | `echo "/usr/bin/tortoiseGitCmd" > ~/.config/togit.ai/tortoisegit.path` |

Environment variable overrides:
- `TOGIT_CMD` - togit.ai executable path
- `TOGIT_DIFF_CONFIG` - diff config file path
- `TOGIT_LOG_CONFIG` - log config file path
- `TOGIT_CONFIG` - revisiongraph config file path
- `TOGIT_TORTOISE_CONFIG` - tortoisegit config file path
- `TOGIT_MENU_STYLE` - menu style (flat/categorized)

---

## Usage

Right-click in Dolphin on:
- **Non-Git folder** → "Init Here", "Clone"
- **Git repository folder** → Repository, Stash, Branch, Settings submenus
- **File in Git repo** → Repository actions + Settings (Delete, Add to .gitignore)

### Commands

| Command | Description |
|---------|-------------|
| `init` | Initialize new git repository |
| `clone <url> [dir]` | Clone repository |
| `open` | Open repository in file manager |
| `fetch` | Fetch from remote |
| `status` | Show working tree status |
| `log` | Show commit log (gitk) |
| `commit` | Open commit dialog (git gui) |
| `pull` | Pull from remote |
| `push` | Push to remote |
| `diff` | Show file diff (BeyondCompare) |
| `repostatus` | Show repository status |
| `rebase` | Interactive rebase |
| `stash list/push/pop/drop/apply` | Stash operations |
| `branch` | Create/switch branch/tag |
| `merge` | Merge branch |
| `cherrypick` | Cherry-pick commit |
| `gitignore` | Add file to .gitignore |
| `remove` / `delete` | Remove file from index (keep locally) |
| `config` | Open config dialog (git gui) |
| `revisiongraph` | Show revision graph (TortoiseGit or gitk) |
| `about` | Show about info |
| `settings` | Show settings info |

---

## Required Dependencies

### Essential
- `git` - Core Git commands

### GUI Dialogs (install one)
- `kdialog` (KDE): `sudo apt install kde-cli-tools`
- `zenity` (GTK): `sudo apt install zenity`

### Git GUI Tools
- `git-gui`: `sudo apt install git-gui` (for commit, branch, merge, cherrypick, rebase, config)
- `gitk`: `sudo apt install gitk` (for log, revisiongraph fallback)

### Diff Tool
- BeyondCompare: Download from scootersoftware.com, configure `diff.path`

### Optional TortoiseGit (via Wine)
- Wine: `sudo apt install wine`
- TortoiseGit: Install via Wine, configure `revisiongraph.path` and `tortoisegit.path`

---

## Development

### Plugin Development
See [KIO_PLUGIN_GUIDE.md](KIO_PLUGIN_GUIDE.md) for detailed C++ plugin development documentation.

### Build Commands
```bash
cd lib/qt6/plugins/kf6/kio/c++
mkdir -p build && cd build
cmake ..
make -j4
```

---

## Troubleshooting

| Issue | Solution |
|-------|----------|
| Plugin not found | Check install path and `QT_PLUGIN_PATH` |
| Actions don't appear | Verify `ServiceTypes` = `KFileItemAction/Plugin` in JSON |
| Wrong context | Check `MimeTypes` filter in JSON |
| `QProcess` warnings | Normal - means commands executed |
| Dialogs don't show | Install `kdialog` or `zenity` |
| `git-gui`/`gitk` not found | Install `git-gui` and `gitk` packages |
| BeyondCompare not found | Install BeyondCompare or configure `diff.path` |

---

## TODO

- [ ] Config-driven commands (`~/.config/togit.ai/commands.json`)
- [ ] Icon suite for all resolution sizes
- [ ] Man page for CLI reference
- [ ] Investigate Revision Graph menu focus issue

---

## License

This project integrates with TortoiseGit but is a separate implementation. TortoiseGit is licensed under GPL-2.0-or-later.