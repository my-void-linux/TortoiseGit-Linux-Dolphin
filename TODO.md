# TODO

- [ ] Consider adding config file support for commands (currently hardcoded in C++ and bash)
  - Optional: ~/.config/togit.ai/commands.json to override/extend defaults
  - Would need JSON parsing in C++ plugin and bash wrapper
  - Low priority - current hardcoded approach works for hello world level

- [ ] Fix diff command to show proper error when BeyondCompare not installed
- [ ] Add error messages to all commands when required tools missing
- [ ] Use BeyondCompare for diff (reference tortoiseGitCmd script)
