---
name: study-notebook
description: NotebookLM-style study notebook. Answers only from the student's sources, with clickable citations, and creates study materials (briefing, study guide, FAQ, timeline, mind map, glossary, podcast script, report, Cornell notes, practice exercises, a simple Feynman-style explanation).
---

# Study notebook

Where it shows up in the app: **Chat › Notebook** mode, the **Studio** panel and the notebook overview.

| File | What it is | Used by (`js/prompts.js`) |
|---|---|---|
| `chat.md` | system prompt of Notebook mode | `notebookSystem()` |
| `studio.md` | system prompt of every Studio output, the overview and the "Explain" buttons | `studioSystem()` |
| `overview.md` | the overview request (JSON) | `overviewPrompt()` |
| `aux-suggest.md` | "Suggest more" in the auxiliary materials (JSON) | `auxSuggestPrompt()` |
| `outputs/*.md` | one request per Studio button | `studioPrompt(item, options)` |

The grounding rules live in `../shared/citations.md`, shared with the Studio. How the chat adds
auxiliary materials (videos, pages… from outside the sources) lives in `../shared/aux-materials.md`,
shared with Guided study.
