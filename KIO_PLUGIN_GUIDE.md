# KDE KIO Plugin Development Guide (KF6/Plasma 6)

## Overview
This document records the process of creating a working KDE Dolphin context menu plugin using `KAbstractFileItemActionPlugin` in C++.

---

## Plugin Architecture

### Plugin Type
- **KAbstractFileItemActionPlugin** - Dynamic context menu actions based on selected files
- Loads via `KPluginFactory` with JSON metadata
- Installs to `kf6/kfileitemaction/` plugin directory

### Key Files
```
lib/qt6/plugins/kf6/kio/c++/
├── CMakeLists.txt
├── gitdolphinplugin.cpp
├── gitdolphinplugin.json
└── build/gitdolphinplugin.so
```

---

## Build System (CMakeLists.txt)

```cmake
cmake_minimum_required(VERSION 3.16)
project(GitDolphinPlugin VERSION 1.0.0)

find_package(ECM REQUIRED NO_MODULE)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
find_package(Qt6 REQUIRED COMPONENTS Core Widgets)
set(CMAKE_MODULE_PATH "/usr/share/ECM/find-modules" ${CMAKE_MODULE_PATH})
find_package(KF6 REQUIRED COMPONENTS I18n Config KIO XmlGui)

set(CMAKE_MODULE_PATH "/usr/share/ECM/kde-modules/" ${CMAKE_MODULE_PATH})
include(KDEInstallDirs)
include(KDECMakeSettings)
include(KDECompilerSettings)

add_library(gitdolphinplugin MODULE gitdolphinplugin.cpp)
target_link_libraries(gitdolphinplugin Qt6::Core Qt6::Widgets KF6::I18n KF6::ConfigCore KF6::WidgetsAddons KF6::KIOCore KF6::KIOWidgets KF6::XmlGui)
set_target_properties(gitdolphinplugin PROPERTIES PREFIX "")

install(TARGETS gitdolphinplugin DESTINATION ${KDE_INSTALL_PLUGINDIR}/kf6/kfileitemaction)
install(FILES gitdolphinplugin.json DESTINATION ${KDE_INSTALL_PLUGINDIR}/kf6/kfileitemaction)
```

**Critical settings:**
- `MODULE` (not `SHARED`) - produces loadable plugin
- `PREFIX ""` - removes `lib` prefix from output filename
- Install to `${KDE_INSTALL_PLUGINDIR}/kf6/kfileitemaction` (not kio/servicemenus)

---

## Plugin Code (gitdolphinplugin.cpp)

```cpp
#include <KAbstractFileItemActionPlugin>
#include <KLocalizedString>
#include <KFileItemListProperties>
#include <KPluginFactory>
#include <QAction>
#include <QDir>
#include <QDebug>
#include <QProcess>
#include <QWidget>

class GitDolphinPlugin : public KAbstractFileItemActionPlugin {
    Q_OBJECT

public:
    GitDolphinPlugin(QObject* parent, const QList<QVariant>& args);
    ~GitDolphinPlugin() override = default;

    QList<QAction*> actions(const KFileItemListProperties& fileItemInfos, QWidget* parentWidget) override;

private slots:
    void onGitInitActionTriggered(const QString& path);
    void onGitStatusActionTriggered(const QString& path);

private:
    QString m_path;
};

GitDolphinPlugin::GitDolphinPlugin(QObject* parent, const QList<QVariant>& args)
: KAbstractFileItemActionPlugin(parent) {
    Q_UNUSED(args);
}

QList<QAction*> GitDolphinPlugin::actions(const KFileItemListProperties& fileItemInfos, QWidget* parentWidget) {
    QList<QAction*> actionList;

    if (fileItemInfos.urlList().size() != 1) {
        return actionList;
    }

    const QUrl url = fileItemInfos.urlList().first();
    if (!url.isLocalFile()) {
        return actionList;
    }

    m_path = url.toLocalFile();
    QDir dir(m_path);
    bool hasGit = dir.exists(".git");
    bool isDir = fileItemInfos.isDirectory();

    if (!hasGit && isDir) {
        QAction* initAction = new QAction(i18n("Gitest Init Here"), parentWidget);
        connect(initAction, &QAction::triggered, this, [this]() { onGitInitActionTriggered(m_path); });
        actionList.append(initAction);
    }

    if (hasGit || !isDir) {
        QAction* statusAction = new QAction(i18n("Gitest Status"), parentWidget);
        connect(statusAction, &QAction::triggered, this, [this]() { onGitStatusActionTriggered(m_path); });
        actionList.append(statusAction);
    }

    return actionList;
}

void GitDolphinPlugin::onGitInitActionTriggered(const QString& path) {
    QProcess::startDetached("togit.ai", {"init"}, path);
    qDebug() << "GitInit triggered for" << path;
}

void GitDolphinPlugin::onGitStatusActionTriggered(const QString& path) {
    QProcess::startDetached("togit.ai", {"status"}, path);
    qDebug() << "GitStatus triggered for" << path;
}

K_PLUGIN_CLASS_WITH_JSON(GitDolphinPlugin, "gitdolphinplugin.json")

#include "gitdolphinplugin.moc"
```

**Key requirements:**
- Inherit from `KAbstractFileItemActionPlugin`
- Implement `actions(const KFileItemListProperties&, QWidget*)` returning `QList<QAction*>`
- Use `K_PLUGIN_CLASS_WITH_JSON` macro for factory registration
- Include `#include "gitdolphinplugin.moc"` at end

---

## Plugin Metadata (gitdolphinplugin.json)

```json
{
    "KPlugin": {
        "Id": "gitdolphinplugin",
        "Name": "Git Dolphin Plugin",
        "Description": "Git context menu actions for Dolphin",
        "ServiceTypes": ["KFileItemAction/Plugin"],
        "MimeTypes": ["inode/directory"]
    }
}
```

**Required fields:**
- `ServiceTypes`: `["KFileItemAction/Plugin"]` - tells KDE this is a file item action plugin
- `MimeTypes`: `["inode/directory"]` - only show for directories (optional filter)

---

## Installation Paths

### System-wide (requires sudo)
```
/usr/lib/qt6/plugins/kf6/kfileitemaction/gitdolphinplugin.so
/usr/lib/qt6/plugins/kf6/kfileitemaction/gitdolphinplugin.json
```

### Per-user (no sudo)
```
~/.local/lib/qt6/plugins/kf6/kfileitemaction/gitdolphinplugin.so
~/.local/lib/qt6/plugins/kf6/kfileitemaction/gitdolphinplugin.json
```

**CRITICAL:** Per-user requires `QT_PLUGIN_PATH`:
```bash
export QT_PLUGIN_PATH=~/.local/lib/qt6/plugins:$QT_PLUGIN_PATH
```

---

## Setting `QT_PLUGIN_PATH` for Per-User Installs

How you export `QT_PLUGIN_PATH` depends on whether you want it in your current shell, across future shell sessions, or for GUI apps launched by your desktop session (such as Dolphin). Because GUI apps launched from a panel, app launcher, or file association often do not inherit variables set only inside an interactive terminal, putting it in a session-wide environment file is usually necessary for Dolphin.

### 1. Current Shell Only (Temporary Testing)

Run it directly in your terminal before launching Dolphin from that same terminal:

```sh
export QT_PLUGIN_PATH="$HOME/.local/lib/qt6/plugins${QT_PLUGIN_PATH:+:$QT_PLUGIN_PATH}"
```

*Verification:* Run `echo "$QT_PLUGIN_PATH"` and confirm it prints `$HOME/.local/lib/qt6/plugins` (plus any prior value).

### 2. Shell Startup Configs (Interactive / Login Shells)

* **Bash:** Add the line to `~/.bashrc` or `~/.bash_profile`.
* **Zsh:** Add the line to `~/.zshrc` or `~/.zprofile`.
* **Fish:** Fish does not use POSIX `${VAR:+...}` syntax; instead add:
```fish
set -gx QT_PLUGIN_PATH "$HOME/.local/lib/qt6/plugins" $QT_PLUGIN_PATH
```

* **POSIX `sh` / `dash`:** Add the `export QT_PLUGIN_PATH=...` line to `~/.profile`.
*Verification:* Open a new shell session and run `echo "$QT_PLUGIN_PATH"` to verify it is set automatically.

### 3. Desktop / GUI Session (So Dolphin Sees It Everywhere)

* **KDE Plasma environment drop-in:** Place an executable script (or environment file depending on your session setup) under `~/.config/plasma-workspace/env/` (for example, `~/.config/plasma-workspace/env/qt-plugin-path.sh`):
```sh
#!/bin/sh
export QT_PLUGIN_PATH="$HOME/.local/lib/qt6/plugins${QT_PLUGIN_PATH:+:$QT_PLUGIN_PATH}"
```

Make it executable with `chmod +x ~/.config/plasma-workspace/env/qt-plugin-path.sh` and log out/back in so Plasma processes inherit it.
* **System-wide / PAM / Display Manager:** If your distro or display manager reads `/etc/environment` or `pam_env`, note that `/etc/environment` expects plain `KEY=VALUE` assignments without shell expansion like `$HOME` or `${...}`—so if you use `/etc/environment`, write an explicit path such as `/home/youruser/.local/lib/qt6/plugins`.
*Verification:* After logging back into your desktop session, launch Dolphin from the application menu (not a terminal) and check if your context-menu action appears.

---

## togit.ai Command Wrapper Installation

The plugin delegates all Git operations to a `togit.ai` command. Install it so the plugin can find it:

### Per-user (recommended for testing)
```bash
mkdir -p ~/.local/bin
ln -sf /home/void/Projects/TortoiseGitLinux/usr/bin/togit.ai ~/.local/bin/togit.ai
# OR copy instead of symlink:
# cp /home/void/Projects/TortoiseGitLinux/usr/bin/togit.ai ~/.local/bin/togit.ai
chmod +x ~/.local/bin/togit.ai
```

### System-wide
```bash
sudo cp /home/void/Projects/TortoiseGitLinux/usr/bin/togit.ai /usr/bin/togit.ai
sudo chmod +x /usr/bin/togit.ai
```

### Custom Location (via `TOGIT_CMD` env var)

The plugin uses `togit.ai` from PATH by default. Override with `TOGIT_CMD`:

```bash
# In ~/.profile, ~/.bashrc, or ~/.config/plasma-workspace/env/togit.ai.sh
export TOGIT_CMD="$HOME/.local/bin/togit.ai"    # user install
export TOGIT_CMD="/usr/bin/togit.ai"            # system install
export TOGIT_CMD="/custom/path/togit.ai"        # custom location
```

For GUI apps (Dolphin), add to Plasma env drop-in:
```bash
cat > ~/.config/plasma-workspace/env/togit.ai.sh <<'EOF'
#!/bin/sh
export TOGIT_CMD="$HOME/.local/bin/togit.ai"
EOF
chmod +x ~/.config/plasma-workspace/env/togit.ai.sh
# Log out/in for Plasma to pick it up
```

### Verify
```bash
togit.ai about
togit.ai init /tmp/test-repo
togit.ai status /tmp/test-repo
```

**Note:** `togit.ai about` shows a GUI dialog (kdialog/zenity). Install one:
```bash
sudo apt-get install kdialog   # KDE Plasma
# or
sudo apt-get install zenity    # GTK
```
Without either, it prints to stdout (check debug log).

### BeyondCompare Diff Config (Optional)

To use a specific BeyondCompare installation for diff, create a config file:

```bash
# Create config directory and file
mkdir -p ~/.config/togit.ai
echo "/home/void/.local/bin/bcompare" > ~/.config/togit.ai/diff.path
```

**Default location:** `~/.config/togit.ai/diff.path`

**Override:** Set `TOGIT_DIFF_CONFIG` env var to use a different config file path.

When configured, `diff` uses the specified tool. Falls back to `bcompare` in PATH, then `git difftool`.

### Required GUI Tools for Full Functionality

Some commands require additional GUI packages:

| Command | Tool Required | Install (Debian/Ubuntu) | Install (Fedora) | Install (Arch) |
|---------|---------------|-------------------------|------------------|----------------|
| `commit`, `rebase`, `config` | `git-gui` | `sudo apt install git-gui` | `sudo dnf install git-gui` | `sudo pacman -S git-gui` |
| `revisiongraph` | `gitk` or TortoiseGit | `sudo apt install gitk` | `sudo dnf install gitk` | `sudo pacman -S gitk` |
| `diff` | `bcompare` (BeyondCompare) | `sudo apt install bcompare` | `sudo dnf install bcompare` | `sudo pacman -S bcompare` |
| `about` dialog | `kdialog` or `zenity` | `sudo apt install kdialog` | `sudo dnf install kdialog` | `sudo pacman -S kdialog` |

**Fallback:** Non-GUI commands (`init`, `clone`, `status`, `log`, `pull`, `push`, `stash`, `remove`) work with just `git`.

---

### TortoiseGit Revision Graph Config (Optional)

To use TortoiseGit's revision graph instead of `gitk`, create a config file with the path to `TortoiseGitProc.exe`:

```bash
# Create config directory and file
mkdir -p ~/.config/togit.ai
echo "/home/void/.wine/drive_c/Program Files/TortoiseGit/bin/TortoiseGitProc.exe" > ~/.config/togit.ai/revisiongraph.path
```

**Default location:** `~/.config/togit.ai/revisiongraph.path`

**Override:** Set `TOGIT_CONFIG` env var to use a different config file path.

When configured, `revisiongraph` calls:
```bash
wine "<path_from_config>" -command revisiongraph -path "<repo_path>"
```

Falls back to `gitk --all` if config missing or TortoiseGit not found.

---

## Build & Install Commands

```bash
# Build
cd lib/qt6/plugins/kf6/kio/c++
mkdir -p build && cd build
cmake ..
make -j4

# Install system-wide (requires sudo)
sudo cp build/gitdolphinplugin.so /usr/lib/qt6/plugins/kf6/kfileitemaction/
sudo cp ../gitdolphinplugin.json /usr/lib/qt6/plugins/kf6/kfileitemaction/

# Install per-user
mkdir -p ~/.local/lib/qt6/plugins/kf6/kfileitemaction
cp build/gitdolphinplugin.so ~/.local/lib/qt6/plugins/kf6/kfileitemaction/
cp ../gitdolphinplugin.json ~/.local/lib/qt6/plugins/kf6/kfileitemaction/
export QT_PLUGIN_PATH=~/.local/lib/qt6/plugins:$QT_PLUGIN_PATH

# Refresh plugin cache
kbuildsycoca6

# Restart Dolphin
pkill dolphin && dolphin &
```

---

## Verification Steps

1. **Build succeeds** - produces `gitdolphinplugin.so` (~75KB)
2. **Plugin discovered** - check with debug logging:
   ```bash
   QT_LOGGING_RULES="*.debug=true" dolphin 2>&1 | grep -i "gitdolphin\|kfileitemaction"
   ```
3. **Plugin loads** - look for "CONSTRUCTED" and "actions() called" in debug output
4. **Context menu appears** - right-click folder:
   - No `.git` → "Gitest Init Here"
   - Has `.git` → "Gitest Status"

---

## Troubleshooting

| Issue | Solution |
|-------|----------|
| Plugin not found | Check install path: `/usr/lib/qt6/plugins/kf6/kfileitemaction/` or `QT_PLUGIN_PATH` |
| Actions don't appear | Verify `ServiceTypes` = `KFileItemAction/Plugin` in JSON |
| Wrong context | Check `MimeTypes` filter in JSON |
| Actions in submenu | Add `"X-KDE-ShowInSubmenu": true` to JSON |
| `QProcess` warnings | Normal - means commands executed |

---

## Key Learnings

1. **KF6 uses `kf6/kfileitemaction/` not `kio/servicemenus/`** for C++ plugins
2. **Base class must be `KAbstractFileItemActionPlugin`** with `actions()` method
3. **Per-user install requires `QT_PLUGIN_PATH`** environment variable
4. **`MODULE` library type** required for loadable plugins
5. **JSON metadata embedded at build time** via `K_PLUGIN_CLASS_WITH_JSON`
6. **`MimeTypes` in JSON** controls when plugin is invoked
7. **Actions appear in main context menu** by default (not submenu)

---

## Alternative: Service Menus (No C++)

For simple static actions, use `.desktop` files in `~/.local/share/kio/servicemenus/`:
- No compilation needed
- Simpler but less dynamic
- Example: `git-servicemenu.desktop` with `Actions=` entries

---

## References

- [KAbstractFileItemActionPlugin API](https://api.kde.org/kabstractfileitemactionplugin.html)
- [KDE Service Menus Docs](https://develop.kde.org/docs/apps/dolphin/service-menus/)
- [KDE Plugin Metadata](https://develop.kde.org/docs/plasma/metadata/)
- [KCoreAddons Plugin Guide](https://api.kde.org/kcoreaddons/html/classKPluginFactory.html)