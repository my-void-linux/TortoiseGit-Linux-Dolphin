# Instructions

- Do NOT add fallbacks. If a tool or path is not configured, fail with an error message. No silent fallbacks to alternative tools.
- Do NOT remove debug messages or clean up code before the user confirms the fix works. Code cleanup only after explicit user approval.
- Hard failures only: no silent failures. Catch all errors in real time.
- Every error must be logged to ~/.config/togit.ai/logs/
