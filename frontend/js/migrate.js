// migrate.js: brings a saved notebook up to the v2 data model (English keys, `schema: 2`).
// Version 1 notebooks (written when the app was in Portuguese) keep their flashcard progress,
// quiz attempts, mind maps and chats. The old Portuguese keys below are legacy markers on purpose.

/** Titles that mean "not named yet": the overview may rename the notebook. */
const UNTITLED = ["Novo caderno", "New notebook"];

export function isUntitled(title) {
  const s = String(title ?? "").trim();
  return !s || UNTITLED.includes(s);
}

const KIND = { guia: "guide", linha: "timeline", mapa: "mindmap", glossario: "glossary", relatorio: "report", nota: "note" };
const CARD = { frente: "front", verso: "back", fonte: "source", tema: "topic", caixa: "box", proxima: "due", acertos: "rightCount", erros: "wrongCount" };
const QUESTION = { pergunta: "question", alternativas: "options", correta: "answer", dica: "hint", explicacao: "explanation", porque_erradas: "whyWrong", tema: "topic", fonte: "source" };
const ATTEMPT = { data: "date", acertos: "right", porTema: "byTopic" };
const NODE = { titulo: "title", fonte: "source", filhos: "children" };
const OVERVIEW = { resumo: "summary", temas: "topics", perguntas: "questions", geradoEm: "generatedAt" };

const isObj = (v) => v != null && typeof v === "object" && !Array.isArray(v);

/** Renames keys in place. If the new key already exists it wins and the old one is dropped. */
function rename(obj, map) {
  if (!isObj(obj)) return obj;
  for (const [from, to] of Object.entries(map)) {
    if (!(from in obj)) continue;
    if (!(to in obj)) obj[to] = obj[from];
    delete obj[from];
  }
  return obj;
}

function migrateNode(node) {
  if (!isObj(node)) return;
  rename(node, NODE);
  if (Array.isArray(node.children)) node.children.forEach(migrateNode);
}

function migrateNote(note) {
  if (!isObj(note)) return;
  if (KIND[note.kind]) note.kind = KIND[note.kind];
  const d = note.data;
  if (!isObj(d)) return;
  if (note.kind === "flashcards") {
    if (Array.isArray(d.cards)) d.cards.forEach((c) => rename(c, CARD));
  } else if (note.kind === "quiz") {
    rename(d, { questoes: "questions", tentativas: "attempts" });
    if (Array.isArray(d.questions)) d.questions.forEach((q) => rename(q, QUESTION));
    if (Array.isArray(d.attempts)) {
      for (const a of d.attempts) {
        rename(a, ATTEMPT);
        if (isObj(a?.byTopic)) Object.values(a.byTopic).forEach((v) => rename(v, { acertos: "right" }));
      }
    }
  } else if (note.kind === "mindmap") {
    rename(d, { raiz: "root" });
    migrateNode(d.root);
  }
}

/** Migrates in place and returns the same notebook. Safe to run again on a v2 notebook. */
export function migrateNotebook(nb) {
  if (!isObj(nb)) return nb;

  if (isObj(nb.chats)) {
    for (const [from, to] of [["caderno", "notebook"], ["guiado", "guided"]]) {
      if (!(from in nb.chats)) continue;
      const old = nb.chats[from];
      if (Array.isArray(old) && !(Array.isArray(nb.chats[to]) && nb.chats[to].length)) nb.chats[to] = old;
      delete nb.chats[from];
    }
  }

  if (Array.isArray(nb.notes)) nb.notes.forEach(migrateNote);
  rename(nb.overview, OVERVIEW);

  nb.schema = 2;
  return nb;
}
