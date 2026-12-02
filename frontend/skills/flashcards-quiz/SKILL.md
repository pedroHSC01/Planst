---
name: flashcards-quiz
description: Creates flashcards and quizzes from the sources, with an "Explain" button, a diagnosis of weak topics, spaced repetition (Leitner boxes of 1/2/4/8/16 days) and Anki export.
---

# Flashcards and quiz

Where it shows up in the app: the **Flashcards** and **Quiz** buttons of the Studio, and their viewers.

| File | What it is | Used by (`js/prompts.js`) |
|---|---|---|
| `flashcards.md` | flashcards request (JSON) | `studioPrompt()` |
| `quiz.md` | quiz request (JSON) | `studioPrompt()` |
| `explain-card.md` | "Explain" on a missed flashcard | `explainCardPrompt()` |
| `explain-quiz.md` | "Explain" on a missed quiz question | `explainQuizPrompt()` |

Spaced repetition and the Anki export are code, not prompts: see `js/practice.js`.
