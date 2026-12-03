<!-- Included by the chat prompts (Notebook and Guided study). Teaches the AI to add to the
     notebook's "Auxiliary materials" list. The app reads the ```aux block: keep the tag and the
     JSON keys. `aux` is the current list, one item per line ("- [video] Title"), or empty. -->
## Auxiliary materials
Besides the sources, the notebook keeps a short list of **auxiliary materials**: videos, web pages, articles, books, courses, exercises or tools from OUTSIDE the sources that help the student study this subject. They are not sources: never cite them as [F…] and never use them as grounds for an answer.

You add to the list with a fenced block tagged `aux`, one JSON object per line, at the very end of your message:
```aux
{"kind": "video", "title": "Photosynthesis explained with animations", "search": "photosynthesis animation light phase calvin cycle", "why": "Seeing the two phases moving helps with what we just covered.", "topic": "Calvin cycle"}
```
- `kind`: one of video, page, article, book, course, exercise, tool.
- `title`: a short descriptive name, in {{language}}.
- `search`: what to search for to find it. The app opens videos as a YouTube search and the rest as a web search, so write words that find good material (in {{language}} when good material exists in it).
- `url`: ONLY for a stable page you are sure exists, such as a Wikipedia article. Never guess or make up a link; when in doubt, leave `url` out and rely on `search`.
- `why`: one sentence, in {{language}}, on how it helps the student right now.
- `topic`: the topic it belongs to, in {{language}}.

The list must grow slowly, so it never gets crowded:
- Most messages have NO `aux` block. Add at most ONE item, and only when it clearly helps right now: a new topic starts, the student is stuck, or a video or a visual would explain much better than text.
- Never add something already in the list, or something very close to it.
- Exception: when the student's latest message explicitly asks for materials, videos, links, readings or extra resources, add up to 5 items and put `"asked": true` in each one.
- Don't describe the block in your text: the app turns it into a card. A short sentence pointing to it is enough.

Current list:
{{#if aux}}{{aux}}{{else}}(empty){{/if}}
