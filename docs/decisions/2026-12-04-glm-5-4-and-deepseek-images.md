# 2026-12-04 · GLM 5.4 through Mistral, and DeepSeek V4.1 Flash reads images

## Context

Issue [#340](https://github.com/fmadore/Kalamu/issues/340), from the provider audit of
2 December: Mistral made Z.ai's GLM 5.4 generally available, and its page for DeepSeek V4.1
Flash now says the model takes "text and image inputs", where the entry of 28 October
([decision](2026-10-28-deepseek-through-mistral.md)) gave it text only. Both changes waited for
a live call. This entry follows Mistral's model pages as they stood on 4 December (the data
behind `docs.mistral.ai/models/zai-glm-5-4`, `zai-glm-5-3-flash` and
`deepseek-v4-flash-1017`) and calls made that day with the maintainer's key: one short request
each, with a strict `json_schema` and `reasoning_effort: low`, on `samples/bulletin.txt`,
`samples/bulletin-page.jpg` and one page of `samples/daily-nebraskan-1911.pdf` sent as a
`document_url`.

GLM 5.3 Flash, also named in the request, was already catalogued with what its page gives
today (text, images and Document QnA; $0.15, $0.03 cached and $0.50 per million tokens); its
entry is unchanged.

## Decision

- **Z.ai GLM 5.4** (`zai-glm-5-4`, generally available since 2 December), for analyses:
  $1.40 input, $0.14 cached input and $4.40 output per million tokens, as GLM 5.3; 1M tokens of
  context and 128k of output; economy mode at half price, its page listing batching. The live
  calls answered under the model name, filled the strict schema, refused `none` ("supported
  values: ['low', 'high', 'max']"), and read the image and the PDF page.
- **Its inputs: text, PDFs and images.** Mistral's page is of two minds: its description says
  "GLM 5.4 also takes images", its data lists text input only and no Document QnA. The live
  calls read both, so the entry follows them, with `max_pages: 1000` as GLM 5.3 Flash.
- **DeepSeek V4.1 Flash reads PDFs and images.** Its page lists image input (not Document QnA);
  the live calls read the image and the PDF page. A scan now goes to it directly instead of
  through text extraction first, and it is offered for tables of contents, whose pages need a
  model that reads images.
- **PDFs follow the live call, not the page's Document QnA flag.** On 27 October GLM 5.3
  answered a PDF live and was still catalogued text only, because its card did not list
  Document QnA. Here a model whose card lists images, and which answered a PDF live, is given
  PDFs too: Document QnA is Mistral's OCR run before the model, the same service for every
  model behind the endpoint. GLM 5.3, whose card lists neither and which refused an image, stays text only.
- **GLM 5.4 replaces GLM 5.3** (`successor: "zai-glm-5-4"`), by the maintainer's choice.
  Mistral's page names no replacement yet (GA, no deprecation date), an exception to the rule
  that only the provider's word sets a successor
  ([decision](2026-11-11-model-successors.md)): the two cost the same, 5.4 reads everything 5.3
  did and images and PDFs besides, and Mistral deprecated GLM 5.2 the day after 5.3 arrived,
  giving third-party models one month's notice. GLM 5.3 leaves New job's choices; a pipeline,
  preset or comparison naming it keeps running it, marked *replaced*, with a button for 5.4.
  The live check's whole GLM job (`roadmap-glm-whole-job`) now runs 5.4.
- `max_output_tokens: 128000` is given to GLM 5.4 only. GLM 5.3 and 5.3 Flash document the same
  limit but are sent none today; adding it would change their requests, and so their cache
  keys, for no gain.
- The model watch maps `zai-glm-5-4` to no OpenRouter entry, as the other models Mistral hosts.
  The catalogue's `revision` is 7.

## Consequences

- Every Mistral model New job offers for analyses now reads scans directly; GLM 5.3, the one
  that read text only, is no longer offered for new work. The engine's test of a text-only
  model refusing a scan keeps using it, as a model still run by what names it.
- Mistral accepted a one-request batch for GLM 5.4 on 4 December, which was still queued
  25 minutes later: the model name is taken by the batch service, but no batch answer, and so
  neither the discount nor how long a batch waits, has been seen. A whole job has not been
  run either: the release live check's `analysis-more-models` now includes it.
- If Mistral withdraws Document QnA for a model whose page does not list it, a PDF sent to it
  fails that document with Mistral's message; the entry then drops `application/pdf`.
