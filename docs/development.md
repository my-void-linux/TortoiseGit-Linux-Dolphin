# Development

Project rules: [`../instructions.md`](../instructions.md) — no fallbacks, no
silent failures (every error notified + logged to
`~/.config/togit.ai/logs/error.log`), no code cleanup before user approval.

## Build

```bash
# Rust config library + CLI
cd togit-config && cargo build --release && cargo test

# C++ plugin (uses libtogit_config.so + togit_config.h from c++/togit-config/)
cd ../lib/qt6/plugins/kf6/kio/c++ && mkdir -p build && cd build
cmake .. && make -j4

# Install user-only (see installation.md for env setup)
cp gitdolphinplugin.so ~/.local/lib/qt6/plugins/kf6/kfileitemaction/
kbuildsycoca6 && pkill dolphin && dolphin &
```

## Test matrix

Run after any change to plugin, library, wrapper, or config handling:

1. **Git folder:** menu shows groups; About top-level and clickable;
   Revision Graph and Log (tortoise) launch TortoiseGitProc windows.
2. **Non-git folder:** Init/Clone + About (top-level) only.
3. **File in repo:** Delete / Add to .gitignore present; About present.
4. **Tool switch (config-only):** add `toolPaths.tortoiselogExe`, point the
   `tortoiselog` template at `{tool:tortoiselogExe}` → still launches;
   remove the key → click shows error naming the key (notification +
   `error.log`); restore.
5. **Registry CLI:** `set/get/remove/test toolPaths.mytool` round-trip;
   `validate` passes with arbitrary keys.
6. **Broken config:** add an unknown top-level key → no menu, notification
   shows the validation error, entry in `error.log`; fix config → menu returns.
7. **First-run creation:** move `config.json` aside → next load creates it
   from defaults (no other config source is read); restore live config after.
8. **Wrapper tools:** Log (gitk) launches configured gitk; unset
   `toolPaths.log` → hard error naming the key (no PATH fallback).
   Diff resolves `toolPaths.diff` only.
9. **Functional smoke:** `git commit`, `git checkout -b test_branch`,
   `git fetch --all` in a scratch repo; `ls -l .git/config` owned by user.

## TODO

- [ ] Rust TUI frontend for config/menu editing (ratatui; `togit-config menus/move/ungroup` exist)
- [ ] Qt settings dialog
- [ ] Icon suite for all resolution sizes
- [ ] Man page for the CLI
- [ ] Investigate Revision Graph menu focus issue
- [ ] Remove the old `usr/share/kio/servicemenus/tortoiseGit.desktop`
      service menu once the KIO plugin fully replaces it (install/uninstall
      paths updated accordingly)
- [ ] Replace `diff` menu entry semantics check: folder diffs use BeyondCompare
      on the directory (via wrapper), file diffs compare HEAD version

## Plugin development notes

- Menu structure, tool resolution, and template execution are config-driven;
  C++ owns only context detection (git/file/folder), visibility filtering,
  About placement, and process execution/error surfacing.
- `actions()` must never render a fallback menu on config load failure.
- Template actions: capture stdout **and** stderr, drain on finish, report
  exit code — never `startDetached` a shell string whose failure would be lost.
- FFI surface lives in `togit-config/include/togit_config.h`; keep the copy in
  `lib/.../c++/togit-config/` in sync (CMake prefers the in-tree copy).
