# TASK

- [x] Implement KDE Dolphin context menu plugin (gitdolphinplugin.so)
- [x] Implement bash wrapper (togit.ai)
- [x] Implement Rust config library (togit-config)
- [x] Add groupName feature to config
- [x] Build and install plugin
- [ ] Test all actions end-to-end in Dolphin
- [x] Begin Rust TUI frontend
- [ ] Implement Qt settings dialog
- [x] AI: Fix built-in defaults hardcoding /home/void; derive paths from runtime home dir
- [x] AI: Verify erased config is recreated with current machine's home paths
- [x] AI: Answer who decided About-never-in-menus and what TUI pieces are missing
- [x] AI: Make About placement user-configurable via menus (default: top-level)
- [x] AI: Implement Rust TUI frontend for togit-config (togit-config tui) and wire settings to it
- [x] AI: Fix stash silent no-op (detached wrapper output/exit code lost)
- [x] AI: Move action catalogue (IDs + display names) into config JSON; TUI and plugin read names from JSON
- [x] AI: Replace hardcoded kitty terminal with toolPaths.terminal from JSON
- [x] AI: Fold actionVisibility into actions catalogue (visible flag); stays version 1, no migration (pre-production)
