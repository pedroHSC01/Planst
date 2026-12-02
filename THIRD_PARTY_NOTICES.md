# Third-party components

Planst ships these third-party files directly in the repository, so it runs offline, without a CDN
and without a package manager on the frontend.

| File(s) | Project | Version | License |
|---|---|---|---|
| `frontend/vendor/marked.esm.js` | [marked](https://github.com/markedjs/marked) | 18.4.0 | MIT |
| `frontend/vendor/purify.es.mjs` | [DOMPurify](https://github.com/cure53/DOMPurify) | 3.5.1 | Apache-2.0 or MPL-2.0 (your choice) |
| `frontend/fonts/atkinson-hyperlegible-*.woff2` | Atkinson Hyperlegible, Braille Institute of America | — | SIL Open Font License 1.1 |
| `frontend/fonts/literata-*.woff2` | Literata, The Literata Project Authors | — | SIL Open Font License 1.1 |
| `frontend/fonts/michroma-*.woff2` | Michroma, Vernon Adams | — | SIL Open Font License 1.1 |

The OFL 1.1 text is in [`frontend/fonts/OFL.txt`](frontend/fonts/OFL.txt). The copyright and license
notices of marked and DOMPurify are in the header of each file in `frontend/vendor/`.

The Rust dependencies (Tauri, serde, tokio, reqwest, pdf-extract, etc.) are downloaded by Cargo at
build time, at the versions pinned in `src-tauri/Cargo.lock`, each under its own license.
