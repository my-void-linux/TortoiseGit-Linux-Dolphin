# TODO

- [ ] Consider adding config file support for commands (currently hardcoded in C++ and bash)
  - Optional: ~/.config/togit.ai/commands.json to override/extend defaults
  - Would need JSON parsing in C++ plugin and bash wrapper
  - Low priority - current hardcoded approach works for hello world level

- [ ] Fix diff command to show proper error when BeyondCompare not installed
- [ ] Add error messages to all commands when required tools missing
- [ ] Use BeyondCompare for diff (reference tortoiseGitCmd script)

- [ ] Remove old tortoiseGit.desktop service menu (usr/share/kio/servicemenus/tortoiseGit.desktop)
  - Replace with KIO plugin approach in install.sh/uninstall.sh
  - Update readme.md to reflect new architecture

- [ ] Remove config files from repo root (diff.path, log.path, menu.style, revisiongraph.path, tortoisegit.path)
  - These are user config files that belong in ~/.config/togit.ai/
  - install.sh should copy defaults from repo or generate them