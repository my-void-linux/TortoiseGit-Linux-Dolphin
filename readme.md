# TortoiseGit Linux Integration

Professional Documentation: Integrating TortoiseGit with KDE Plasma

---

## Links & Resources

* [TortoiseGit Automation Commands](https://tortoisegit.org/docs/tortoisegit/tgit-automation.html)
* [Dolphin Service Menu Documentation](https://develop.kde.org/docs/apps/dolphin/service-menus/)
* [Create a Man Page (Guide)](https://www.cyberciti.biz/faq/linux-unix-creating-a-manpage/)
* [TortoiseGit Issue Tracker (Issue #3595)](https://gitlab.com/tortoisegit/tortoisegit/-/issues/3595)

---

## Integration Guide: TortoiseGit on KDE Plasma

To achieve seamless integration between TortoiseGit (via Wine) and the KDE Dolphin file manager, follow these configuration steps.

**1. Icon Placement**
To ensure the TortoiseGit icon appears correctly within the desktop environment, place your icon assets in the standard Breeze theme directory:

* `/usr/share/icons/breeze/apps/48/`

**2. Dolphin Service Menu Configuration**
Service menus allow you to trigger TortoiseGit commands directly from the Dolphin right-click context menu. Place your `tortoiseLog.desktop` (and other action files) in one of the following directories:

* **User-specific:** `~/.local/share/kio/servicemenus`
* **System-wide:** `/usr/share/kio/servicemenus`
* **Legacy (Pre-KDE 5.85):** `/home/$USER/.local/share/kservices5/`

*Note: Ensure files have execute permissions (`chmod +x filename.desktop`). To verify your environment version, run:* `kf5-config --version`

**3. Script Execution**
Place your `rungitcmd.sh` helper script in a directory within your system `$PATH` to allow global execution:

* **Personal:** `~/.local/bin`
* **System-wide:** `/usr/local/bin`

**4. External Diff Tool Configuration**
To utilize TortoiseGit's visual comparison features, configure the external tool path in TortoiseGit settings as follows:

* `wineconsole start /unix /bin/bash tortoiseGitCmd compare %base %mine`

---

## Installation

### Using the Install Script

The repository includes an installation script that handles all required files:

```bash
./install.sh
```

The script will prompt you to choose between:

* **User-only installation**: Installs to `~/.local/share/icons/`, `~/.local/bin/`, and `~/.local/share/kio/servicemenus/`

* **System-wide installation**: Installs to `/usr/share/icons/`, `/usr/bin/`, and `/usr/share/kio/servicemenus/` (requires sudo)

### Manual Installation

If you prefer manual installation:

1. **Icons**: Copy the icon files to your icon theme:

   ```bash
   cp -r usr/share/icons/hicolor/* ~/.local/share/icons/hicolor/
   # or for system-wide:
   sudo cp -r usr/share/icons/hicolor/* /usr/share/icons/hicolor/
   ```

   Then update the icon cache:

   ```bash
   gtk-update-icon-cache ~/.local/share/icons/hicolor/
   # or system-wide:
   sudo gtk-update-icon-cache /usr/share/icons/hicolor/
   ```

2. **Command script**: Copy to your bin directory:

   ```bash
   cp usr/bin/tortoiseGitCmd ~/.local/bin/
   chmod +x ~/.local/bin/tortoiseGitCmd
   ```

3. **Desktop file**: Copy to the service menus directory:

   ```bash
   cp usr/share/kio/servicemenus/tortoiseGit.desktop ~/.local/share/kio/servicemenus/
   ```

### Uninstallation

To remove all installed files:

```bash
./uninstall.sh
```

---

### Configuration File

The `tortoiseGitCmd` script supports an optional configuration file for customizing paths and settings.

**Location:**
The script looks for configuration in this order of priority:
1. `--config /path/to/file.conf` command-line flag
2. `TORTOISEGIT_CONFIG` environment variable
3. `$HOME/.config/tortoiseGit.conf` (default)

**Available Options:**

| Variable | Default | Description |
|----------|---------|-------------|
| `TORTOISEGIT_PATH` | `$HOME/.wine/drive_c/Program Files/TortoiseGit/bin/TortoiseGitProc.exe` | Path to TortoiseGitProc.exe |
| `COMPARE_TOOL` | `meld` | External diff tool for compare command |
| `WINE_PATH` | `wine` | Wine binary path |
| `WINE_PREFIX` | `$HOME/.wine` | Wine prefix directory |
| `GIT_PATH` | `git` | Git executable path |

**Example Configuration File:**
```bash
# ~/.config/tortoiseGit.conf
TORTOISEGIT_PATH="$HOME/.wine/drive_c/Program Files/TortoiseGit/bin/TortoiseGitProc.exe"
COMPARE_TOOL="meld"
WINE_PATH="wine"
WINE_PREFIX="$HOME/.wine"
GIT_PATH="git"
```

**6. Debug Mode**
Enable debug output by setting the `DEBUG` environment variable:
```bash
DEBUG=true tortoiseGitCmd log /path/to/repo
```

---

### Frequently Asked Questions (Q&A)

* **Q: Can I use portable Git?**
* **A:** Yes, portable configurations are supported.

* **Q: Can I use portable TortoiseGit?**
* **A:** Yes, portable instances of TortoiseGit are functional within this setup.

---

#### Troubleshooting & Known Issues

(Tested on version 8.21 and 11.x; behavior may vary across versions)

| Issue | Recommended Solution |
| --- | --- |
| **Installation stops at 'Install' button** | Ensure `wine32bit` is installed on your system or use wine 9+ |
| **Git installation hangs at completion** | Terminate the process; the installation is typically complete. |
| **Delete prompts for folder, not file** | The underlying deletion action is functioning as intended despite the prompt. |
| **Remote branch color hides name** | Modify the branch color scheme in TortoiseGit settings. |
| **Case-sensitive file naming conflicts** | Caution is advised. Use the command line for resolution or monitor [Issue #3595](https://gitlab.com/tortoisegit/tortoisegit/-/issues/3595). |
| **Delete branch failure in Revision Graph** | The menu closes upon hovering. Use CLI: `git branch -d <branchname>` and `git push origin --delete <branchname>`. |

---

#### Development Roadmap (TODO)

* [ ] **Icon Suite:** Standardize and add icons for all necessary resolution sizes.
* [ ] **Documentation:** Create and package a man page for easier CLI reference.
* [ ] **Investigation:** Audit the Revision Graph menu focus issue to restore native UI functionality.