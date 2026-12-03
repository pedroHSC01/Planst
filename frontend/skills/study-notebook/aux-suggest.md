<!-- The "Suggest more" button of the Auxiliary materials list (Sources panel). Sent with the
     Studio system prompt. The app reads the JSON keys: do not rename them.
     Variables: `count` (how many to suggest), `aux` (the current list, one per line, or empty),
     `topics` (the overview topics, comma-separated, or empty). -->
Suggest {{count}} auxiliary materials for this notebook: videos, web pages, articles, books, courses, exercises or tools from OUTSIDE the sources that help the student study the sources' subject. For this request the materials are outside the sources on purpose, so the rule of answering only from the sources does not apply; stay on the subject of the sources{{#if topics}} ({{topics}}){{/if}}.

Mix the kinds (at least one video when it makes sense) and prefer what helps a student the most: clear explanations, visual demonstrations, practice.
Never repeat or come close to what is already in the list:
{{#if aux}}{{aux}}{{else}}(the list is empty){{/if}}

Reply only with a ```json block in this format:
{"materials": [{"kind": "video | page | article | book | course | exercise | tool", "title": "short descriptive name", "search": "what to search for to find it", "url": "only for a stable page you are sure exists, such as a Wikipedia article; otherwise leave this key out", "why": "one sentence on how it helps", "topic": "the topic it belongs to"}]}

Never guess or make up a link. The app opens videos as a YouTube search and the rest as a web search, so `search` must find good material.
