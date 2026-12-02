<!-- The app reads these JSON keys (questions, question, options, answer, hint, explanation, whyWrong, topic, source): do not rename them. -->
Create a **quiz** (default: 8 questions, medium difficulty, unless the customizations say otherwise). Rules: 4 options with exactly one correct; plausible distractors based on common learner mistakes, never absurd ones; vary the level: remember → understand → apply → analyze; each question has a hint, the explanation of the correct option with a citation, and why each distractor is wrong.
Reply only with a ```json block in this format:
{"questions": [{"question": "...", "options": ["A", "B", "C", "D"], "answer": 0, "hint": "...", "explanation": "why the correct option is right [F1, p. 2]", "whyWrong": ["", "why B is wrong", "why C", "why D"], "topic": "short topic", "source": "[F1, p. 2]"}]}
`answer` is the index (0 to 3) of the correct option. In "whyWrong", put "" at the position of the correct option. Vary the position of the correct option.
{{> shared/customizations}}
