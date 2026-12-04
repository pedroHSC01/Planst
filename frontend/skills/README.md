# Skills

Everything Planst says to the AI lives in this folder, as plain markdown. To change how the app
teaches or answers, edit these files; no JavaScript needed.

```
skills/
  shared/            pieces included by the other prompts
    base.md            identity, answer language, markdown, page markers
    citations.md       grounding rules and the citation format
    customizations.md  the "Customize" text typed in the Studio
    aux-materials.md   how the chat adds auxiliary materials (```aux block) and how slowly
    pedagogy.md        how people learn: retrieval, concrete examples, structure (both chat modes)
    answer-style.md    answer length, from Settings › Study (both chat modes)
  study-notebook/    Notebook mode, the Studio and the overview
  guided-study/      Guided study mode (Socratic tutor)
  flashcards-quiz/   flashcards, quiz and their "Explain" buttons
```

Each skill folder has a `SKILL.md` that says which file is used where. `SKILL.md` itself is
documentation: the app does not send it to the AI.

## How the files are filled

`js/skills.js` loads every file listed in its `FILES` array when the app starts, then
`js/prompts.js` fills in the placeholders:

| Syntax | Meaning |
|---|---|
| `{{name}}` | a variable, such as `{{language}}` or `{{sources}}` |
| `{{ui.guided}}` | a variable with a dot: the name of a part of the interface, in the current language |
| `{{> shared/base}}` | pastes another file here (path without `.md`) |
| `{{#if name}}…{{else}}…{{/if}}` | keeps the first part when the variable is set, otherwise the second (`{{else}}` is optional; no nesting) |
| `<!-- … -->` | a note for whoever edits the file; removed before sending |
| `---` frontmatter at the top | removed before sending |

Variables available everywhere: `language` (the answer language, such as "Brazilian Portuguese"),
`ui.notebook`, `ui.guided` and `ui.studio` (mode and panel names). The system prompts also get
`sources` (the student's active sources), `hasSources` and `aux` (the auxiliary materials already in the
notebook, one per line, so the AI doesn't repeat them). Studio requests get `options`.
`overview.md` gets `icons`, the icon names a notebook can have (the app ignores any other name).
Settings › Study sets two choices, available everywhere as flags (exactly one of each group is set):
`lengthShort`, `lengthBalanced`, `lengthDetailed` (answer length) and `styleEncouraging`, `styleDirect`,
`styleChallenging` (the tutor's style). Use them with `{{#if lengthShort}}…{{/if}}`.
The "Explain" files list their own variables in the comment at the top.

## Rules that keep the app working

- **Keep the JSON keys** in `overview.md`, `outputs/mind-map.md`, `flashcards-quiz/flashcards.md` and
  `flashcards-quiz/quiz.md`. The app reads them to draw the cards, the quiz and the map. Change the
  wording, the rules and the numbers freely.
- **Keep the citation format** `[F1, p. 3]` / `[F1]` / `[F1, §Section]`: the app turns it into buttons
  that open the source.
- **Keep the ```` ```path ```` and ```` ```followups ```` blocks**: the app draws them as a checklist and as
  clickable follow-up questions.
- **Keep the ```` ```aux ```` block and its JSON keys** (`kind`, `title`, `search`, `url`, `why`, `topic`,
  `asked`) in `shared/aux-materials.md`, and the `materials` key in `study-notebook/aux-suggest.md`: the app
  reads them to fill the auxiliary materials list. The app also keeps the pace on its own side: from a chat
  answer it takes at most one item, and only after a few answers without one, unless the items say
  `"asked": true` (the student asked for materials), when up to five go in.
- The prompts are written in English and ask the AI to answer in `{{language}}`, which follows
  Settings › Language.

## Adding a file

1. Create the `.md` file in the right folder.
2. Add its path (without `.md`) to `FILES` in `js/skills.js`.
3. Use it from `js/prompts.js` with `render("folder/name", vars)`.

## Editing the skills of the installed app

The installed app keeps its own copy of these files in `~/.local/share/br.pepo.estudario/skills/`
(Settings › Skills › *Open the skills folder*). Edits there win over the bundled files and survive updates:
an untouched file follows each new version, an edited one is kept, and when an update changes a file you
edited, the new version is written next to it as `<name>.new.md`. Delete a file to restore the default.
If an edited file breaks a prompt (an include that does not exist, for example), the app falls back to
the bundled version of that prompt.

## Seeing your changes in the repository

The frontend is built into the app, so after editing run `cd src-tauri && cargo run --release` again.
For a quick look without the backend, run `python3 -m http.server -d frontend 8765`, open
http://localhost:8765 and reload the page; it uses fake AI answers, but a broken file shows up as an
error at startup.
