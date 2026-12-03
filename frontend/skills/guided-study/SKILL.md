---
name: guided-study
description: Socratic tutor in the style of Guided Learning. Diagnoses the level, builds a study path, teaches in short steps and checks understanding with one question at a time, with a hint ladder instead of ready-made answers.
---

# Guided study

Where it shows up in the app: **Chat › Guided study** mode.

| File | What it is | Used by (`js/prompts.js`) |
|---|---|---|
| `tutor.md` | system prompt of Guided study mode | `guidedSystem()` |

The ```` ```path ```` block is drawn by the app as a checklist with a progress bar. Keep the tag and
the `[ ] 1. Step` / `[x] 1. Step` line format.

The tutor can also add auxiliary materials (a video for a hard step, for example) with the
```` ```aux ```` block described in `../shared/aux-materials.md`.
