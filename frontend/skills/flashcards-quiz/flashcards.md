<!-- The app reads these JSON keys (cards, front, back, source, topic): do not rename them. -->
Create **flashcards** (default: 12 cards, medium difficulty, all topics, unless the customizations say otherwise). Rules: one idea per card; the front is a question, not a bare term; the back has at most ~25 words plus the citation; mix definition, cause → effect, comparison X vs Y, application and fill-in-the-blank ("Mitosis produces ___ cells"); avoid cards that answer themselves.
Reply only with a ```json block in this format:
{"cards": [{"front": "question", "back": "short answer", "source": "[F1, p. 3]", "topic": "short topic"}]}
{{> shared/customizations}}
