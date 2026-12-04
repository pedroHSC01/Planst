# Changelog

`scripts/release.sh <version>` publishes the section of the matching version as the release notes.

## 0.3.1

The first stable version of the 0.3 series: it brings everything from 0.3.0 beta (palettes, Settings in
tabs, study preferences, reworked skills, new Studio materials) to everyone, plus new icons.

**English**

- **New icons everywhere.** The emojis that worked as icons are now drawn SVG icons that follow the theme
  and palette colors and stay sharp at any size: the 13 Studio materials, the kinds of auxiliary material
  (video, page, article, book, course, exercise, tool) and the saved notes.
- **An icon for each notebook.** 20 subject icons (biology, chemistry, physics, math, programming, history,
  law, economics, health, languages, arts, music, astronomy, engineering and more). The AI picks one when it
  names a new notebook, and you can change it by clicking the icon next to the title. Notebooks that had an
  emoji get the matching icon on their own.
- Everything from 0.3.0 beta: six palettes with light and dark versions, text size and reading font,
  Settings in tabs, study preferences (answer length and tutor style), skills grounded in how people learn,
  and Cornell notes, practice exercises and *Explain it simply* in the Studio.

**Português**

- **Ícones novos em todo lugar.** Os emojis que faziam papel de ícone viraram ícones SVG desenhados, que
  seguem as cores do tema e da paleta e ficam nítidos em qualquer tamanho: os 13 materiais do Estúdio, os
  tipos de material auxiliar (vídeo, página, artigo, livro, curso, exercício, ferramenta) e as notas salvas.
- **Um ícone para cada caderno.** 20 ícones de assunto (biologia, química, física, matemática, programação,
  história, direito, economia, saúde, idiomas, artes, música, astronomia, engenharia e outros). A IA escolhe
  um quando dá nome a um caderno novo, e você troca clicando no ícone ao lado do título. Cadernos que tinham
  um emoji recebem o ícone correspondente sozinhos.
- Tudo da 0.3.0 beta: seis paletas com versão clara e escura, tamanho do texto e fonte de leitura,
  Configurações em abas, preferências de estudo (tamanho das respostas e estilo do tutor), skills baseadas
  em como aprendemos, e notas Cornell, exercícios e *Explicação simples* no Estúdio.

## 0.3.0-beta.1

Beta: try it from the releases page. Installed apps don't update to betas on their own.

**English**

- **New look.** Six palettes, each with a light and a dark version: Notebook (the classic one), Forest,
  Sepia, Ocean, Amethyst and High contrast. Also a text size (small, medium, large) and a reading font for
  answers and notes (serif or sans serif). Everything previews right away, and *Cancel* undoes it.
- **Settings redesigned** into tabs: Appearance, AI, Study, Search and skills, and About (version, updates,
  what's new, source code, report a problem). It opens on the last tab you used.
- **Study preferences.** Answer length (short, balanced, detailed) for the chat, and the Guided study
  tutor's style (encouraging, direct, challenging).
- **Skills reworked.** A shared `pedagogy.md` brings how people learn into both chat modes (recall instead
  of rereading, concrete examples first, structure, common mistakes, mixed practice), and
  `answer-style.md` applies the answer length. The tutor opens a returning session with quick recall
  questions, and the Notebook mode says plainly when the sources don't cover a question.
- **Three new Studio materials:** Cornell notes, practice exercises (basic to challenge, with an answer
  key) and *Explain it simply* (the Feynman technique).
- The connection indicator stays on one line in narrow windows. Updates now use the repository's new
  address (`pedroHSC01/Planst`).

**Português**

- **Visual novo.** Seis paletas, cada uma com versão clara e escura: Caderno (a clássica), Floresta,
  Sépia, Oceano, Ametista e Alto contraste. Também tamanho do texto (pequeno, médio, grande) e a fonte de
  leitura das respostas e notas (serifada ou sem serifa). Tudo aparece na hora, e *Cancelar* desfaz.
- **Configurações redesenhadas** em abas: Aparência, IA, Estudo, Pesquisa e skills, e Sobre (versão,
  atualizações, novidades, código-fonte, relatar um problema). Ela abre na última aba usada.
- **Preferências de estudo.** Tamanho das respostas (curtas, equilibradas, detalhadas) no chat e o estilo do
  tutor do Estudo guiado (encorajador, direto, desafiador).
- **Skills reformuladas.** Um `pedagogy.md` comum leva aos dois modos do chat o que se sabe sobre como
  aprendemos (lembrar em vez de reler, exemplos concretos primeiro, estrutura, erros comuns, prática
  misturada), e o `answer-style.md` aplica o tamanho das respostas. O tutor retoma uma sessão com perguntas
  rápidas de revisão, e o modo Caderno diz com clareza quando as fontes não cobrem a pergunta.
- **Três materiais novos no Estúdio:** notas Cornell, exercícios (do básico ao desafio, com gabarito) e
  *Explicação simples* (técnica de Feynman).
- O indicador de conexão fica numa linha só em janelas estreitas. As atualizações agora usam o novo
  endereço do repositório (`pedroHSC01/Planst`).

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
