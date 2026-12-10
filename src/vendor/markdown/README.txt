marked 18.4.1 (MIT licence, see LICENSE-marked) and DOMPurify 3.5.1
(Apache-2.0 or MPL-2.0, used here under Apache-2.0, see LICENSE-dompurify).
From npm, unmodified apart from removing the source-map comment:
  marked/lib/marked.esm.js  -> marked.js
  dompurify/dist/purify.es.mjs -> purify.js
Used by the Markdown reader (src/js/mdreader.js): marked turns the text into
HTML, DOMPurify strips scripts and other unsafe markup before it is shown.
