# Changelog

`scripts/release.sh <version>` publishes the section of the matching version as the release notes.

## 0.2.2

**English**

- **Shortcuts under every chat message.** Copy, edit, send again and delete your messages; copy, save as a
  note, get a new answer and delete the AI's. Deleting can be undone, and anything that replaces later
  messages asks first.
- **Real links in the auxiliary materials.** A click now opens the video or the page itself, not a list of
  search results. The AI gets a `web_search` tool (DuckDuckGo for pages, YouTube for videos, no key needed),
  so models without a search of their own, such as OpenRouter and Ollama models, can find links too; Claude
  Code uses its own search. When a model can't search, the app searches the item itself and keeps the best
  result (this also fixes the items you already have). The chat shows "Searching the web: …" meanwhile, and
  Settings › Web search turns it off. The skills `shared/aux-materials.md` and
  `study-notebook/aux-suggest.md` now ask for real links.
- **Links open as a new tab in the browser you already have open** (AppImage). The browser used to start
  with the AppImage's libraries and settings, which could make it open a separate window.

**Português**

- **Atalhos embaixo de cada mensagem do chat.** Copiar, editar, enviar de novo e apagar as suas mensagens;
  copiar, salvar como nota, gerar nova resposta e apagar as da IA. Apagar pode ser desfeito, e o que
  substitui mensagens seguintes pergunta antes.
- **Links de verdade nos materiais auxiliares.** O clique agora abre o vídeo ou a página, e não uma lista de
  resultados de busca. A IA ganhou uma ferramenta `web_search` (DuckDuckGo para páginas, YouTube para
  vídeos, sem chave), então modelos sem pesquisa própria, como os do OpenRouter e do Ollama, também acham
  links; o Claude Code usa a pesquisa dele. Quando o modelo não consegue pesquisar, o app pesquisa o item e
  guarda o melhor resultado (isso também corrige os itens que você já tem). Enquanto isso, o chat mostra
  "Pesquisando na web: …", e Configurações › Pesquisa na web desliga a função. As skills
  `shared/aux-materials.md` e `study-notebook/aux-suggest.md` agora pedem links reais.
- **Os links abrem como nova aba no navegador que já está aberto** (AppImage). Antes, o navegador iniciava
  com as bibliotecas e configurações do AppImage, o que podia fazê-lo abrir uma janela separada.

## 0.2.1

**English**

- **Icon in the dock and in the app menu (Linux).** The AppImage now adds Planst to the app menu, with its
  icon, the first time it runs. Before, the dock showed a generic icon because nothing linked the window to
  Planst. If the AppImage moves, the entry follows it; if it is deleted, the entry disappears.
- The source files now all have names Windows accepts, and the checks catch a bad one before a release
  (the 0.2.0 Windows build first failed on `aux.js`, a reserved name on Windows).

**Português**

- **Ícone no dock e no menu de aplicativos (Linux).** O AppImage agora adiciona o Planst ao menu de
  aplicativos, com o ícone, na primeira vez que abre. Antes, o dock mostrava um ícone genérico porque nada
  ligava a janela ao Planst. Se o AppImage mudar de lugar, a entrada acompanha; se for apagado, ela some.
- Todos os arquivos do código agora têm nomes que o Windows aceita, e as verificações pegam um nome ruim
  antes de lançar (a versão de Windows da 0.2.0 falhou na primeira vez por causa do `aux.js`, um nome
  reservado no Windows).

## 0.2.0

**English**

- **Web pages as sources.** *Add URL* in the Sources panel downloads a page or a PDF link and adds its main
  text as a source, without menus and footers. The source keeps its address, with a button to open the
  original in the browser.
- **Auxiliary materials.** A new list at the bottom of the Sources panel for videos, pages, articles, books,
  courses, exercises and tools from outside your sources. The AI adds them little by little while you chat
  (at most one at a time, every few answers), or more at once when you ask for them; *Suggest more* asks for
  three new ones and *Add link* adds your own. Suggestions open as a YouTube or web search instead of
  made-up links; a page can become a source with one click. The skills teach the models to use the list
  (`shared/aux-materials.md`, `study-notebook/aux-suggest.md`).
- Fixed: after closing a flashcard deck, quiz or other note, the Studio cards could keep the wrong height and
  their text spilled over the borders.

**Português**

- **Páginas da web como fontes.** *Adicionar URL* no painel Fontes baixa uma página ou um link de PDF e
  adiciona o texto principal como fonte, sem menus nem rodapés. A fonte guarda o endereço, com um botão para
  abrir o original no navegador.
- **Materiais auxiliares.** Uma lista nova no fim do painel Fontes para vídeos, páginas, artigos, livros,
  cursos, exercícios e ferramentas de fora das suas fontes. A IA adiciona aos poucos enquanto você conversa
  (no máximo um por vez, a cada algumas respostas), ou mais de uma vez quando você pede; *Sugerir mais* pede
  três novos e *Adicionar link* adiciona os seus. As sugestões abrem como busca no YouTube ou na web, em vez
  de links inventados; uma página vira fonte com um clique. As skills ensinam os modelos a usar a lista
  (`shared/aux-materials.md`, `study-notebook/aux-suggest.md`).
- Corrigido: depois de fechar flashcards, quiz ou outra nota, os cartões do Estúdio podiam ficar com a altura
  errada e o texto vazava pelas bordas.

## 0.1.1

**English**

- **Windows version.** `Planst_0.1.1_x64_setup.msi` installs Planst (Start menu entry, uninstaller, and
  Microsoft Edge WebView2 if it is missing). `Planst_0.1.1_x64_portable.zip` has a `Planst.exe` that runs
  without installing.
- On Windows the app finds Claude Code as `claude.exe` (native installer) or `claude.cmd` (npm), runs it
  without flashing console windows, and opens the skills folder in Explorer.
- The Windows builds do not update themselves yet: download new versions from the releases page.
  The Linux AppImage keeps updating automatically.

**Português**

- **Versão para Windows.** `Planst_0.1.1_x64_setup.msi` instala o Planst (atalho no menu Iniciar,
  desinstalador e o Microsoft Edge WebView2, se faltar). `Planst_0.1.1_x64_portable.zip` traz um `Planst.exe`
  que roda sem instalar.
- No Windows o app encontra o Claude Code como `claude.exe` (instalador nativo) ou `claude.cmd` (npm), roda
  ele sem abrir janelas de terminal e abre a pasta das skills no Explorer.
- As versões de Windows ainda não se atualizam sozinhas: baixe as novas na página de releases.
  O AppImage do Linux continua se atualizando automaticamente.

## 0.1.0

First public release.

**English**

- **Notebooks grounded in your sources.** Add PDFs, text or Markdown files, or paste notes, and chat with
  them. Every answer cites its source and page (`[F1, p. 3]`); clicking a citation opens the page.
- **Guided study.** A Socratic tutor that checks what you already know, builds a study path, teaches in
  short steps and asks one question at a time, with a ladder of hints instead of ready-made answers.
- **Studio.** Briefing, study guide, FAQ, timeline, mind map, glossary, podcast script and custom report,
  plus **flashcards** (spaced repetition with Leitner boxes, Anki export) and **quizzes** (an "Explain"
  button for every wrong answer and a diagnosis of your weak topics).
- **Any AI provider.** Claude Code CLI (uses your Claude Pro/Max subscription), Anthropic API, OpenAI,
  Google Gemini, OpenRouter, DeepSeek, Groq, Mistral, Ollama, LM Studio or any OpenAI-compatible server.
- **Editable skills.** Every prompt is a Markdown file. Settings › Skills opens your copy; your edits are
  kept when the app updates.
- **Automatic updates** (AppImage). New versions are downloaded in the background and checked against a
  signature; your notebooks, settings and edited skills are never touched.
- **English and Brazilian Portuguese** interface (Settings › Language); the AI answers in the same language.
- Dark theme by default, light theme and "System".

**Português**

- **Cadernos baseados nas suas fontes.** Adicione PDFs, textos ou arquivos Markdown, ou cole anotações, e
  converse com eles. Cada resposta cita a fonte e a página (`[F1, p. 3]`); clicar na citação abre a página.
- **Estudo guiado.** Um tutor socrático que descobre o que você já sabe, monta uma trilha, ensina em etapas
  curtas e faz uma pergunta por vez, com uma escada de dicas em vez de respostas prontas.
- **Estúdio.** Briefing, guia de estudo, FAQ, linha do tempo, mapa mental, glossário, roteiro de podcast e
  relatório, além de **flashcards** (revisão espaçada com caixas de Leitner, exportação para o Anki) e
  **quizzes** (botão "Explicar" em cada erro e diagnóstico dos temas fracos).
- **Qualquer provedor de IA.** Claude Code CLI (usa sua assinatura Claude Pro/Max), API da Anthropic,
  OpenAI, Google Gemini, OpenRouter, DeepSeek, Groq, Mistral, Ollama, LM Studio ou qualquer servidor
  compatível com OpenAI.
- **Skills editáveis.** Cada prompt é um arquivo Markdown. Configurações › Skills abre a sua cópia; suas
  edições são mantidas quando o app atualiza.
- **Atualizações automáticas** (AppImage). As versões novas são baixadas em segundo plano e conferidas por
  assinatura; seus cadernos, configurações e skills editadas nunca são mexidos.
- Interface em **português do Brasil e inglês** (Configurações › Idioma); a IA responde no mesmo idioma.
- Tema escuro por padrão, tema claro e "Sistema".
