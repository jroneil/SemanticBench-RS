# Phase 16 educational acceptance

> **Phase 16A update (2026-12-17).** Phase 16A sanitized private references in current historical prompts and acceptance records; see [Phase 16A privacy remediation](PHASE-16A-PRIVACY-REMEDIATION.md). This file remains the Phase 16 educational record.

**Review basis:** exploratory first-time-learner reading of the public documentation, a clean-room installation, command/result checks and a chapter-by-chapter documentation review. This is an editorial/educational acceptance record, not an independent audit.

**Assessment:** A developer who knows programming but is new to Rust, Hugging Face/Candle, embeddings or information retrieval can follow the intended progression with the documented limitations. The quick-start application run, the Python/Rust comparison and the public experiments are reachable. The tutorial is not a from-scratch build for Chapters 09–14, and the optional BGE/E5 models are future work, not supported runtime paths.

## First-time learner assessment

- **Entry points:** the root README gives a direct quick start and three paths (build, preserve prompts/AI-assisted development, research). The tutorial index and learning-path matrix make the sequence and evidence discoverable.
- **Quick run:** a clean clone can fetch/build the backend, download the pinned model, build the synthetic indexes, install the frontend and run the loopback application. The Phase 16 clean-room verified this.
- **Python reference:** the reference setup is explicit, but the first Python run needs network access to complete Sentence Transformers metadata that the Rust loader does not download. The first offline attempt failed; the corrected documentation now states this. Once completed, offline Python and parity pass.
- **Core concepts:** tokenization, embedding, cosine similarity, BM25, RRF, exact identifiers, chunking, context enrichment, persistent/incremental indexes and parity are explained in the intended order. The README and architecture distinguish model inference, retrieval, indexing and model training. The project performs no model training or fine-tuning.
- **Expected output:** chapters give observed output or values and distinguish them from actual runs in other environments. The clean-room confirmed the pinned model outputs and the representative retrieval results.
- **Working directory and environment:** Phase 16 added repository-root cues to Chapters 09, 10, 11, 13 and 14 and model-cache exports where the model/tokenizer is used.
- **Limits and honesty:** the documentation discloses authored synthetic labels, private acceptance limits, hardware-dependent timings, historical measurements, missing tags, missing Paper 01 and the restored Phase 09 prompt's unverified provenance.

## Chapter coverage

| Chapter | Coverage verified | Finding / Phase 16 action |
|---|---|---|
| 01 Hugging Face fundamentals | Model card, revision, tokenizer/weights, embedding basics, next-chapter links | Updated forward-looking wording that implied later chapters did not exist. |
| 02 Python reference | Venv, locked CPU dependencies, model download, reference vectors, tests | Added explicit first-online-run cache guidance and the clean-room evidence. Python tests passed 4/4. |
| 03 Rust and Candle | Pinned model, Candle inference, tokenizer/pooling/normalization comparison | No blocking defect found. The clean-room fresh download and cached offline run passed. |
| 04 Embedding parity | Fixture, tolerances, parity commands and tests | Corrected tutorial-index wording that implied Python is required to run the Rust parity example; Python is needed for regeneration/tests. |
| 05 Semantic search | Cosine search, indexing/query distinction, expected rankings, troubleshooting | Added concise troubleshooting; no command defect found. |
| 06 BM25 | BM25 mechanics, lexical baseline, expected output, troubleshooting | Added concise troubleshooting; no command defect found. |
| 07 Axum API | Router, endpoints, tests, historical state | Named the historical implementation commit `d8d4fe402c5a44ef679a3e168a29ed69e69e9bdd` (`chapt7`); no chapter-07 tag exists. |
| 08 Next.js interface | Local UI, proxy, loopback binding, browser tests | Loopback/unauthenticated/cache warnings remain clear; Phase 15B verified listeners. |
| 09 Hybrid retrieval | RRF, exact identifiers, API, evidence, limits | Added the Phase 09 revision `974843679600ddddf67e344d8bd08cdfde5fa145` to the guide; added working-directory and cache guidance. |
| 10 Directory source | Directory discovery, safety, IDs, acceptance, limits | Added working-directory guidance; corrected current test counts; recorded the private-acceptance privacy blocker. |
| 11 Chunking | Heading/fixed strategies, source locations, examples, evaluation | Corrected `chunking_demo` (loads the model for its tokenizer; does not embed/persist); added model-cache exports and working-directory guidance; corrected current counts. |
| 12 Persistence | Cache-only, inspect, rebuild, two-shell environment, lifecycle | Working two-shell instructions and warnings; Phase 15B/16 clean-room verified. |
| 13 Context enrichment | Semantic/BM25 inputs, budgets, tails, source-only identifiers, trade-offs | Added minimal example, working-directory and cache guidance; no model-training implication. |
| 14 Incremental indexing | Change detection, reuse, compatibility, fallback, benchmark limits | Added model-cache exports and working-directory guidance; status updated to completed Phase 15B/16. |

## Learning paths

- **Run quickly:** root README quick start → backend/frontend → open the local UI. Verified in the clean room.
- **Learn concepts:** Paper 00 → Chapters 01–14, with Chapter 09–14 guided implementation studies. The sequence and evidence links are present.
- **Study implementation/evidence:** Phase guides, prompts, learning-path matrix, white-paper register and RELEASE notes. Historical versus current counts are distinguished.
- The three paths are companions, not runtime dependencies. The project still does not train or fine-tune models; it runs a pretrained encoder and deterministic retrieval/indexing code.

## Documentation defects corrected

1. Current status said Phase 15B verification was pending. Updated to Phase 15B complete and Phase 16 preparation complete with documented limitations and owner-controlled publication.
2. Chapter 07 promised a historical revision that was not recorded; added commit `d8d4fe402c5a44ef679a3e168a29ed69e69e9bdd`.
3. Chapter 11 incorrectly said `chunking_demo` did not load the model; corrected.
4. Current RUN test counts showed 3 hybrid/83 total; corrected to 5 hybrid/85 total. Historical phase counts were preserved.
5. README called the cache command list read-only while it included `index rebuild`/`index remove`; relabelled.
6. Chapters 11 and 14 omitted the cached-model exports used by model/tokenizer commands; added.
7. Chapters 09/10/11/13/14 lacked repository-root cues; added.
8. Configuration said concurrency accepted a positive integer; corrected to 1–64. RUN's mode table now includes `incremental`.
9. Chapter 09 promised phase revisions the guide did not record; added the implementation/evidence revision.
10. Point-in-time wording in Chapters 01/02 and the tutorial index was corrected where it falsely said features/tests did not yet exist; current test counts in Phase 09/10/11 guides were distinguished from historical counts.
11. Python first-run cache requirements were made explicit after the clean-room failed with an offline Rust-only cache.

## Remaining educational gaps and limitations

- Chapters 09–14 are guided studies of existing phases, not from-scratch build chapters.
- There is no `chapter-07` or `chapter-09`–`chapter-14` tag; Chapter 07 now names its commit.
- No numbered Paper 01 is committed; Paper 05 is Phase 14A.
- Optional BGE-small/E5-small models are not implemented supported runtime choices. The default and only runtime model is the pinned MiniLM.
- The private acceptance is not fully reproducible from public inputs and its historical records retain private metadata; the Phase 16 privacy review is a release blocker.
- The Phase 09 restored prompt remains product-owner-supplied content with historical provenance unverified.
- The final Phase 16 validation rendered all 12 Mermaid diagrams successfully; non-Linux platforms and optional models were not verified.
