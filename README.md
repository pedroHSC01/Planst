# Planst

A desktop study app in the style of Gemini Notebook / NotebookLM, built with **Tauri 2 + Rust**.
It brings three study skills together in one place:

| Where in the app | Skill | What it does |
|---|---|---|
| Chat › **Notebook** | study-notebook | Answers only from your sources, with clickable citations like `[F1, p. 3]` |
| Chat › **Guided study** | guided-study | Socratic tutor: diagnosis, a step-by-step path, one question at a time, a ladder of hints |
| **Studio** panel | study-notebook + flashcards-quiz | Briefing, study guide, FAQ, timeline, mind map, glossary, podcast script, report, Cornell notes, practice exercises, a simple explanation (Feynman), **flashcards** (Leitner spaced repetition + Anki export) and **quiz** (with "Explain" and a per-topic diagnosis) |

![A notebook in Planst: sources on the left, the chat in the middle, the Studio on the right](docs/notebook.png)

*A notebook: your sources on the left, the chat in the middle and the Studio on the right. When you add
sources, the AI writes an overview with the main topics and questions to start with. The answers cite the
sources they came from (`[F1]`, `[F2]`), and clicking a citation opens that source.*

## Sources and auxiliary materials

- **Sources** are what the AI answers from: PDFs, text and Markdown files, pasted notes and **web pages**.
  *Add URL* downloads a page (or a PDF link), keeps its main text without menus and footers, and remembers
  the address so you can open the original. Pages built only with JavaScript or behind a login have little
  text to read; for those, copy the text and use *Paste text*.

  ![The Add URL dialog](docs/add-url.png)
- **Auxiliary materials** (bottom of the Sources panel) are videos, pages, articles, books, courses,
  exercises and tools from *outside* your sources. They are never used in the answers. The AI adds them
  little by little while you chat: at most one at a time, and only every few answers, so the list stays
  short. Ask for more in the chat ("any videos on this?") or with *Suggest more*, and add your own with
  *Add link*. Every item opens the material itself: the AI searches the web (see *Web search* below) and
  gives the link of the video or page it found. When a model can't search, the app searches the item's
  words itself and keeps the best result, so a click never lands on a page of search results.
  A page from the list can become a source with one click. A video link pasted in *Add URL* goes to this list.

![Auxiliary materials in the chat and in the Sources panel](docs/auxiliary-materials.png)

Under each message there are shortcuts: copy, edit (your message is sent again with the change), send
again, a new answer in place of the AI's, and delete (with *Undo*). The ones that change the past of the
conversation ask before replacing the messages that came after.

*In the first answer the AI added a single video, because it fit what was being explained. When the student
asked for materials, it added two more at once. Each answer shows a card with what it added, and the list
in the Sources panel keeps everything, with a "new" tag on what you haven't opened yet.*

## Studying with the Studio and the tutor

The **Studio** turns your sources into study material. Everything you generate is saved under *Saved notes*,
so you can come back to it later.

| Flashcards | Quiz |
|---|---|
| ![A flashcard showing its answer](docs/flashcards.png) | ![A quiz question answered wrong, with the explanation](docs/quiz.png) |
| Flip the card (`Space`) and say whether you got it right. The cards you miss come back sooner (Leitner boxes), and *Export to Anki* saves them for Anki. | Each wrong option explains why it is wrong, and *Explain* asks the AI to go over the question with you. At the end you get a per-topic diagnosis. |

![A mind map of the sources](docs/mind-map.png)

*The mind map opens and closes branch by branch; clicking a topic asks the chat to explain it.*

![Guided study: a study path with a check question](docs/guided-study.png)

*In **Guided study** the tutor first checks what you already know, builds a path of short steps and asks a
question at each one, instead of handing over the answer. The chips above the box ("easier", "another
example", "test me"…) steer the lesson.*

## Download

From the [latest release](https://github.com/pedroHSC01/planst/releases/latest):

| System | File | How |
|---|---|---|
| Linux | `Planst_<version>_amd64.AppImage` | make it executable and run it (below); updates itself |
| Windows | `Planst_<version>_x64_setup.msi` | installer: Start menu entry, uninstaller, adds WebView2 if missing |
| Windows | `Planst_<version>_x64_portable.zip` | unzip and double-click `Planst.exe`, no installation |

On Windows the files are not code-signed yet, so SmartScreen may say "Windows protected your PC": click
**More info › Run anyway**. Windows data lives in `%APPDATA%\br.pepo.estudario\`. The Windows builds do not
update themselves yet; download new versions from the releases page.

On Linux:

```bash
chmod +x Planst_*_amd64.AppImage
./Planst_*_amd64.AppImage
```

It runs on any recent x86-64 Linux desktop. For PDFs, `pdftotext` (package `poppler-utils`) gives the best text;
without it the app uses its built-in extractor. To pick an AI provider, see below.

The first time it runs, the AppImage adds Planst to the app menu with its icon
(`~/.local/share/applications/planst.desktop`), so you can open it from there and pin it to the dock. If you
move the AppImage, the entry follows it the next time you open it; if you delete it, the entry disappears.
File managers still show the AppImage file itself with a generic icon: that is normal for AppImages.

### Updates

Beta versions (such as `0.3.0-beta.1`) are published as GitHub *pre-releases*: installed apps don't update
to them, so download a beta from the releases page if you want to try it. A beta updates itself to the next
stable version.

The Linux AppImage updates itself: a few seconds after it opens (and every 6 hours while it stays open) it checks the
latest release, downloads the new version in the background, checks its signature and asks you to restart.
Turn it off in Settings › **Updates**. Updates never touch your data, which lives outside the AppImage in
`~/.local/share/br.pepo.estudario/`: notebooks, settings and your edited skills.

## Appearance and study preferences

Settings (⚙) is split into tabs: **Appearance**, **AI**, **Study**, **Search and skills** and **About**.

- **Appearance**: light, dark or system mode; six palettes (Notebook, Forest, Sepia, Ocean, Amethyst and
  High contrast), each with a light and a dark version; text size; and the reading font of answers and
  notes (Literata, a serif, or Atkinson Hyperlegible). Changes show up right away; *Cancel* puts the old
  look back.
- **Study**: the length of the chat answers (short, balanced or detailed) and the style of the Guided
  study tutor (encouraging, direct or challenging). The skills receive them as variables.

## Interface languages

The interface comes in **Brazilian Portuguese** and **English**. Pick one in Settings (⚙) › **Language**:
`Português (Brasil)`, `English` or `System` (follows your `LANG`). The AI answers in the interface language.

## AI providers

Planst does not depend on Claude alone. In Settings (⚙) › **AI provider** you choose who it talks to:

![The Settings window: theme, language, AI provider and model](docs/settings.png)

| Group | Provider | What you need |
|---|---|---|
| Subscription | **Claude Code CLI** (default) | `claude` installed and logged in with your Pro/Max account. No extra cost; it counts against your plan limit |
| Cloud | **Anthropic API** | An `sk-ant-…` key (console.anthropic.com), billed per use |
| Cloud | **OpenAI** | A key from platform.openai.com |
| Cloud | **Google Gemini** | A key from Google AI Studio (has a free tier) |
| Cloud | **OpenRouter** | One key gives access to many models from many vendors |
| Cloud | **DeepSeek**, **Groq**, **Mistral** | A key from each service |
| On your computer | **Ollama** / **LM Studio** | The program running and a downloaded model. Free and offline |
| Advanced | **Other OpenAI-compatible** | Base URL (`…/v1`), a model and, if the server asks for it, a key |

Each provider keeps its own model and key, so you can switch between them without retyping anything.
For providers without a fixed model list, type the model name or use **Load models**, which asks the
provider itself what is available. Keys are stored only in `~/.local/share/br.pepo.estudario/settings.json`
(permission 600) and never pass through the embedded browser: every call goes out from Rust.

### Web search

The AI can search the web while it answers, to find real links for the auxiliary materials. Planst gives
every provider a `web_search` tool that searches **DuckDuckGo** (pages) and **YouTube** (videos) without any
key, so models with no search of their own (OpenRouter, Ollama, LM Studio…) can use it too. The chat shows
"Searching the web: …" while it happens. Claude Code uses its own web search instead. Models that don't
support tools simply answer without it. Turn it off in Settings › **Web search**; the searches send only the
search words.

> The prompts were written and tested with Claude. Other models work, but small ones (especially local
> ones) may get the JSON format of flashcards, quiz and mind map wrong. If that happens, generate again
> or use a larger model.

### Example: Ollama, free and offline

```bash
curl -fsSL https://ollama.com/install.sh | sh
ollama pull llama3.2          # or qwen2.5, gemma3, mistral…
```
Then: Settings › AI provider › **Ollama (local)** › Load models › pick one › Save.

## Build from source (Zorin OS / Ubuntu 24.04 or Debian 12+)

Everything the app uses is already in this repository: the frontend libraries (marked, DOMPurify) and the
fonts live in `frontend/vendor/` and `frontend/fonts/`, and the prompts of the three skills are plain
markdown files in `frontend/skills/`. You do not need to install any skill or download anything from a
CDN. Only the system tools are missing, and the script below installs them:

```bash
git clone https://github.com/pedroHSC01/planst.git
cd planst
./scripts/install-dependencies.sh      # apt (WebKitGTK, GTK, poppler) + Rust via rustup, if missing
```

Then pick an AI provider (see the section above). The most common ones:

- **Claude Code CLI (uses the Pro/Max subscription):** install Node.js 18+ and run
  `npm install -g @anthropic-ai/claude-code`, then run `claude` once to log in (leave with `/exit`).
- **Any provider with an API key** (Anthropic, OpenAI, Gemini, OpenRouter…): nothing to install,
  paste the key in Settings › AI provider.
- **Ollama / LM Studio:** install the program and download a model.

Run the app (it compiles the first time, which takes a few minutes):

```bash
cd src-tauri
cargo run --release
```

`pdftotext` (package `poppler-utils`) is optional: without it, the app uses the PDF extractor built into Rust.

### Build an AppImage yourself

```bash
cargo install tauri-cli --version "^2" --locked
cd src-tauri && cargo run --release        # just run it
```

Bundles are signed for the updater, so `cargo tauri build` needs a signing key. Generate your own with
`cargo tauri signer generate -w ~/.tauri/planst.key`, put the public key in `tauri.conf.json` ›
`plugins.updater.pubkey`, and build with `TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/planst.key)"`.

### Publishing a new version (maintainers)

1. Add a `## <version>` section to [CHANGELOG.md](CHANGELOG.md) and commit it.
2. Run `scripts/release.sh <version>` (for example `scripts/release.sh 0.2.0`).

The script sets the version, runs the tests, builds the signed AppImage, writes `latest.json` and publishes the
GitHub release. Every installed AppImage picks it up on its next check. The private key
(`~/.tauri/planst.key`) must never be committed; keep a backup, because without it installed apps cannot update.

> If the app says it could not find `claude`, open Settings and paste the path that
> `which claude` prints in the terminal. Apps started from the GNOME menu do not always inherit the terminal's PATH.

## Tests

```bash
cd src-tauri && cargo test                          # CLI/SSE parsers and prompt assembly
node tests/check-frontend.mjs                       # every skill file exists; pt-BR and English have the same keys
python3 -m pip install -r tests/requirements.txt    # only for the end-to-end test
python3 -m playwright install chromium
python3 tests/e2e.py                                # full flow in the browser, with the mock; screenshots in tests/shots/
```

To test the CLI bridge without spending usage: Settings › Claude Code path → `tests/fake-claude.sh`.

## Editing the skills

How Planst teaches and answers is not in the code: every prompt is a markdown file (one folder per skill, plus
`shared/` for the pieces they have in common).

- **In the installed app:** Settings › **Skills** › *Open the skills folder* opens your own copy
  (`~/.local/share/br.pepo.estudario/skills/`). Edit a file and restart the app. Files you edit are kept
  when Planst updates; if an update changes a file you edited, the new version is saved next to it as
  `<name>.new.md`. Delete a file to restore the default.
- **In the repository:** the defaults live in `frontend/skills/`. The frontend is built into the app, so after
  editing run `cargo run --release` again (or reload the browser preview below).

The file format, the `{{variables}}` and `{{> includes}}`, and how to add a new output are documented in
[`frontend/skills/README.md`](frontend/skills/README.md).

## Structure

```
planst/
  scripts/           install-dependencies.sh, release.sh (publishes a version)
  .github/workflows/ ci.yml (tests on every push), windows.yml (MSI + portable zip for each release)
  tests/             cargo test lives in Rust; check-frontend.mjs, e2e.py (Playwright) and fake-claude.sh are here
  src-tauri/         Rust backend: notebooks (JSON), PDF extraction, bridge to the AI providers
    src/ai/          AI providers: catalog, Claude CLI, Anthropic API, OpenAI-compatible, cancellation
    src/updater.rs   automatic updates from GitHub Releases (AppImage)
    src/desktop.rs   AppImage desktop integration: app menu entry and icon (Linux)
    src/skills.rs    the user's editable copy of the skills, kept across updates
    src/i18n.rs      language resolution and the Rust-side messages in both languages
    src/settings.rs  active provider + each provider's model/key/address + language (migrates the old format)
    src/extract.rs   pdftotext → pdf-extract (fallback), marks [[page N]]
    src/web.rs       web pages as sources (download + main text), link previews, opening links in the browser
    src/storage.rs   ~/.local/share/br.pepo.estudario/notebooks/*.json
  frontend/          plain HTML/CSS/JS (ES modules), no bundler
    skills/          the prompts, as markdown: edit these to change how the app teaches and answers
    locales/         interface texts: en.js and pt-BR.js (same keys)
    js/i18n.js       t(), language selection, static-HTML translation
    js/skills.js     loads the skill files and fills in their placeholders
    js/prompts.js    builds each prompt from the skill files
    js/practice.js   Leitner, quiz/flashcard JSON parsing, Anki export
    js/materials.js  auxiliary materials: reading the AI's ```aux blocks, pacing, the list in the Sources panel
    js/updates.js    checks, downloads and offers to restart for a new version
    js/migrate.js    upgrades notebooks saved by older versions
    js/mock-tauri.js lets you open the frontend in a browser without Rust (to check the visuals)
```

To check only the visuals, without compiling: `python3 -m http.server -d frontend 8765` and open http://localhost:8765
(the mock answers with sample content).

## Theme

The app opens in the **dark theme**. The ☀/☾ button at the top switches between light and dark, and in
Settings › Theme you can choose **System**, which follows your desktop's light/dark mode. The colors live in
`frontend/styles.css`, in the `:root[data-theme="dark"]` block.

![Planst in the dark theme, with a mind map open](docs/dark-theme.png)

## Shortcuts

`Enter` sends · `Shift+Enter` adds a line break · `Ctrl+K` focuses the chat · Flashcards: `Space` flips, `1` missed, `2` got it · Quiz: `1`–`4` pick the option.

## License

Planst is released under the [MIT License](LICENSE).

## Third-party licenses

Libraries and fonts included in the repository, with their licenses: see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
