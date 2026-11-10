# Bugs of the original

Every bug or oddity of the original: where, intent, effect, and what the
port does (kept / fixed / option) and why.

## Candidates (to be confirmed)

- **`snd ` 417 "LevelClear" is empty** (0 sample frames). Either the
  level-clear sound was lost when the resources were edited, or it is
  meant to be silent. To check: who plays 417, and whether the original
  plays anything at a level's end. Port: open.
