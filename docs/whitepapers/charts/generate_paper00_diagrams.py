#!/usr/bin/env python3
"""Generate the conceptual SVG figures for Paper 00, AI Where It Matters.

The figures are intentionally conceptual. Project-specific values come from
paper00-sources.json and the committed Phase 14 benchmark. The script uses only
the Python standard library and the shared SVG helpers in
generate_contextual_enrichment_charts.py. It never reads private source content
and never overwrites an existing white-paper figure.
"""
from __future__ import annotations

import json
from pathlib import Path
from typing import Sequence

import generate_contextual_enrichment_charts as base

ROOT = Path(__file__).resolve().parents[3]
CHART_DIR = Path(__file__).resolve().parent
SOURCES_PATH = CHART_DIR / "paper00-sources.json"
BENCHMARK_PATH = ROOT / "benchmarks" / "chapter-14-incremental-indexing.json"

NEURAL = "#5b4b8a"
MATH = "#2f6f4e"
CONVENTIONAL = "#4e5f8a"
DATA = "#9a651b"

ROLES = {
    "neural": {"fill": "#f3f0fa", "stroke": NEURAL, "badge": "NN", "pattern": "url(#neuralHatch)"},
    "math": {"fill": "#eef6f0", "stroke": MATH, "badge": "MATH"},
    "conventional": {"fill": "#eef0f7", "stroke": CONVENTIONAL, "badge": "APP"},
    "data": {"fill": "#fbf3e3", "stroke": DATA, "badge": "DATA", "pattern": "url(#storeDots)"},
}


def pattern_defs() -> str:
    return (
        "<defs>"
        '<pattern id="neuralHatch" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(38)">'
        '<rect width="7" height="7" fill="#f3f0fa"/>'
        f'<line x1="0" y1="0" x2="0" y2="7" stroke="{NEURAL}" stroke-width="2"/>'
        "</pattern>"
        '<pattern id="storeDots" width="8" height="8" patternUnits="userSpaceOnUse">'
        '<rect width="8" height="8" fill="#fbf3e3"/>'
        f'<circle cx="2" cy="2" r="1.1" fill="{DATA}"/>'
        f'<circle cx="6" cy="6" r="1.1" fill="{DATA}"/>'
        "</pattern>"
        "</defs>"
    )


def badge(x: float, y: float, label: str, color: str) -> str:
    width = 15 + len(label) * 6.2
    return (
        base.rect(x, y, width, 17, fill=color, radius=3)
        + base.text(x + width / 2, y + 12, label, size=8.2, fill="#ffffff", anchor="middle", weight="700")
    )


def role_box(
    x: float,
    y: float,
    width: float,
    height: float,
    title: str,
    lines: Sequence[str] = (),
    *,
    role: str = "conventional",
    title_size: float = 11.5,
) -> str:
    spec = ROLES[role]
    if role == "data":
        parts = [
            f'<rect x="{x:.1f}" y="{y:.1f}" width="{width:.1f}" height="{height:.1f}" rx="8" fill="{spec["fill"]}" stroke="{spec["stroke"]}" stroke-width="1.4" stroke-dasharray="5 3"/>',
        ]
    else:
        parts = [
            base.rect(x, y, width, height, fill=spec["fill"], stroke=spec["stroke"], radius=8, stroke_width=1.4),
        ]
    if "pattern" in spec:
        parts.append(base.rect(x + 1, y + 1, 9, height - 2, fill=spec["pattern"], stroke="none"))
    parts.append(badge(x + width - 52, y + 7, spec["badge"], spec["stroke"]))
    parts.append(base.text(x + 15, y + 23, title, size=title_size, weight="700"))
    for index, line in enumerate(lines):
        parts.append(base.text(x + 15, y + 41 + index * 14, line, size=9.2, fill=base.MUTED))
    return "".join(parts)


def role_mini(x: float, y: float, role: str) -> str:
    spec = ROLES[role]
    parts = [base.rect(x, y, 42, 19, fill=spec["fill"], stroke=spec["stroke"], radius=4, stroke_width=1.2)]
    if "pattern" in spec:
        parts.append(base.rect(x + 1.5, y + 1.5, 6, 16, fill=spec["pattern"], stroke="none"))
    parts.append(base.text(x + 25, y + 13.5, spec["badge"], size=7.2, fill=spec["stroke"], anchor="middle", weight="700"))
    return "".join(parts)


def role_legend(x: float, y: float) -> str:
    items = [
        ("Neural inference", "neural"),
        ("Math / statistical retrieval", "math"),
        ("Conventional software", "conventional"),
        ("Data / persistence", "data"),
    ]
    parts = []
    cursor = x
    for label, role in items:
        parts.append(role_mini(cursor, y, role))
        parts.append(base.text(cursor + 50, y + 14, label, size=10.5))
        cursor += 50 + len(label) * 5.5 + 28
    return "".join(parts)


def callout(x: float, y: float, width: float, title: str, lines: Sequence[str], *, role: str = "conventional") -> str:
    spec = ROLES[role]
    parts = [base.rect(x, y, width, 62 + len(lines) * 14, fill="#ffffff", stroke=spec["stroke"], radius=6, stroke_width=1.2)]
    parts.append(base.rect(x + 1, y + 1, 7, 60 + len(lines) * 14, fill=spec["fill"], stroke="none"))
    parts.append(base.text(x + 18, y + 21, title, size=11.5, weight="700", fill=spec["stroke"]))
    for index, line in enumerate(lines):
        parts.append(base.text(x + 18, y + 40 + index * 14, line, size=9.2, fill=base.MUTED))
    return "".join(parts)


def write_figure(name: str, width: int, height: int, title: str, desc: str, body: str) -> None:
    base.write_svg(name, width, height, title, desc, pattern_defs() + body)


def figure_1() -> None:
    width, height = 1120, 720
    body = [
        base.header(
            width,
            "AI is one architectural component, not the whole architecture",
            "Traditional software makes every rule explicit. An AI-powered application still needs explicit preparation, aggregation, validation and application behavior around its learned component.",
            right_note="Fig. 00-1",
        ),
        role_legend(40, 100),
        base.rect(30, 138, 500, 450, fill="#fbfcfc", stroke="#cfdbd3", radius=10, stroke_width=1.2),
        base.text(50, 166, "Traditional software", size=15, weight="700"),
        base.text(50, 187, "Rules are written by developers.", size=10.5, fill=base.MUTED),
        role_box(90, 210, 380, 70, "Input", ["record, request or file"], role="conventional"),
        base.arrow(280, 282, 280, 306),
        role_box(90, 318, 380, 70, "Explicit rules", ["validation, calculation, control flow"], role="conventional"),
        base.arrow(280, 390, 280, 414),
        role_box(90, 426, 380, 70, "Deterministic output", ["repeatable for the same input"], role="conventional"),
        base.rect(590, 138, 500, 450, fill="#fbfcfc", stroke="#cfdbd3", radius=10, stroke_width=1.2),
        base.text(610, 166, "AI-powered application", size=15, weight="700"),
        base.text(610, 187, "A learned model is embedded in an explicit pipeline.", size=10.5, fill=base.MUTED),
        role_box(640, 200, 400, 58, "Input", ["user question or document"], role="conventional"),
        base.arrow(840, 260, 840, 272),
        role_box(640, 274, 400, 58, "Deterministic preparation", ["discovery, normalization, chunking, validation"], role="conventional"),
        base.arrow(840, 334, 840, 346),
        role_box(640, 348, 400, 64, "Neural inference", ["learned representation; one component"], role="neural"),
        base.arrow(840, 414, 840, 426),
        role_box(640, 428, 400, 58, "Deterministic aggregation", ["ranking, thresholds, persistence, audit"], role="conventional"),
        base.arrow(840, 488, 840, 500),
        role_box(640, 502, 400, 58, "Output", ["result with provenance and explicit limits"], role="conventional"),
        base.text(40, 632, "The learned model contributes a representation or prediction. It does not become the controller of authorization, data integrity, accounting or application policy.", size=10.7, fill=base.MUTED),
        base.text(40, 652, "The interface, persistence, retrieval algorithms, tests and failure handling remain ordinary software engineering work.", size=10.7, fill=base.MUTED),
        base.footer(width, height, "Conceptual figure. Source: README.md, docs/ARCHITECTURE.md and the Phase 09–14 implementation guides."),
    ]
    write_figure(
        "fig-00-1-traditional-vs-ai.svg",
        width,
        height,
        "Traditional software versus an AI-powered application",
        "Two panels compare an explicit-rule application with an AI-powered application in which neural inference is one component surrounded by deterministic preparation, aggregation, validation and output handling.",
        "".join(body),
    )


def figure_2() -> None:
    width, height = 1120, 650
    body = [
        base.header(
            width,
            "From text to a 384-dimensional embedding",
            "The model input pipeline used by SemanticBench-RS. Only the transformer forward pass executes learned parameters.",
            right_note="Fig. 00-2",
        ),
        role_legend(40, 100),
        role_box(40, 142, 190, 88, "Input text", ["document passage or query"], role="data"),
        base.arrow(232, 186, 258, 186),
        role_box(262, 142, 190, 88, "Tokenizer", ["deterministic tokenization", "special tokens added"], role="conventional"),
        base.arrow(454, 186, 480, 186),
        role_box(484, 142, 190, 88, "Token IDs + mask", ["IDs; attention mask", "padded to the batch"], role="data"),
        base.arrow(676, 186, 702, 186),
        role_box(706, 142, 190, 88, "Transformer", ["Candle forward pass", "learned weights"], role="neural"),
        base.arrow(898, 186, 924, 186),
        role_box(928, 142, 150, 88, "Token states", ["contextual vectors"], role="data"),
        base.line(1003, 232, 1003, 272, stroke=base.MUTED, width=1.2),
        base.line(1003, 272, 200, 272, stroke=base.MUTED, width=1.2, dash="4 4"),
        base.arrow(200, 272, 200, 300),
        role_box(165, 304, 230, 86, "Mean pooling", ["average over attended", "token states"], role="math"),
        base.arrow(397, 347, 423, 347),
        role_box(427, 304, 230, 86, "L2 normalization", ["divide by the vector norm", "length becomes 1"], role="math"),
        base.arrow(659, 347, 685, 347),
        role_box(689, 304, 230, 86, "Embedding vector", ["384 dimensions", "query or document input"], role="data"),
        callout(
            40,
            428,
            1060,
            "Deterministic operations surround the learned network",
            [
                "Tokenization, attention masking, mean pooling and L2 normalization are explicit calculations; they are not separately trained networks.",
                "The same pipeline is used for document passages and queries. The document path runs during indexing or update; the query path runs on each search.",
                "The current project supports one pinned model: sentence-transformers/all-MiniLM-L6-v2, revision 1110a243fdf4706b3f48f1d95db1a4f5529b4d41, with 384 dimensions and CPU float32 inference through Candle.",
            ],
        ),
        base.footer(width, height, "Source: backend/src/lib.rs and backend/src/chunking.rs; pinned model card; Phase 14 guide."),
    ]
    write_figure(
        "fig-00-2-text-to-embedding.svg",
        width,
        height,
        "Text-to-embedding pipeline",
        "A pipeline from input text through tokenization, tokens and attention mask, the transformer, token states, mean pooling and L2 normalization to a 384-dimensional embedding.",
        "".join(body),
    )


def figure_3() -> None:
    width, height = 1120, 650
    body = [
        base.header(
            width,
            "Indexing and query execution are separate paths",
            "Document preparation can run ahead of time and be persisted. Query execution embeds the question, compares it with stored representations and returns source text with provenance.",
            right_note="Fig. 00-3",
        ),
        role_legend(40, 100),
        base.text(40, 150, "Document preparation (one-time; rerun for changed documents)", size=14, weight="700"),
        role_box(30, 172, 190, 88, "Source documents", ["directory or synthetic corpus"], role="data"),
        base.arrow(222, 216, 248, 216),
        role_box(252, 172, 190, 88, "Discover and read", ["normalize; row/line provenance"], role="conventional"),
        base.arrow(444, 216, 470, 216),
        role_box(474, 172, 190, 88, "Prepare passages", ["chunking; optional context"], role="conventional"),
        base.arrow(666, 216, 692, 216),
        role_box(696, 172, 190, 88, "Embed passages", ["Candle; 384-d"], role="neural"),
        base.arrow(888, 216, 914, 216),
        role_box(918, 172, 170, 88, "Persist index", ["passages, embeddings, BM25"], role="data"),
        base.text(40, 316, "Query execution (recurring)", size=14, weight="700"),
        role_box(30, 338, 190, 88, "User query", ["natural-language question"], role="data"),
        base.arrow(222, 382, 248, 382),
        role_box(252, 338, 190, 88, "Embed query", ["Candle; same model"], role="neural"),
        base.arrow(444, 382, 470, 382),
        role_box(474, 338, 190, 88, "Compare and rank", ["cosine; BM25; exact IDs"], role="math"),
        base.arrow(666, 382, 692, 382),
        role_box(696, 338, 190, 88, "Hybrid ranking", ["RRF k=60; constraints"], role="conventional"),
        base.arrow(888, 382, 914, 382),
        role_box(918, 338, 170, 88, "Return results", ["source text; provenance"], role="data"),
        base.line(1003, 262, 1003, 292, stroke=base.MUTED, width=1.2, dash="4 4"),
        base.line(1003, 292, 569, 292, stroke=base.MUTED, width=1.2, dash="4 4"),
        base.arrow(569, 292, 569, 336, color=base.MUTED),
        base.text(580, 287, "stored representations", size=9.4, fill=base.MUTED),
        base.text(40, 470, "Cosine similarity compares a query vector with stored vectors. The stored document vectors were produced earlier; the comparison itself does not run the embedding model.", size=10.7, fill=base.MUTED),
        base.text(40, 490, "The index also stores BM25 statistics and source provenance. Exact identifiers are constrained by a separate source-only map; contextual identifiers are not treated as exact matches.", size=10.7, fill=base.MUTED),
        callout(
            40,
            520,
            1060,
            "Why this separation matters",
            [
                "Indexing pays the document embedding cost once per compatible collection state. Query execution pays only the query embedding and retrieval work.",
                "Persisted embeddings are reusable data, not a second model. The retrieval comparison and hybrid fusion remain deterministic and testable.",
            ],
        ),
        base.footer(width, height, "Source: backend/src/search.rs, backend/src/directory_index.rs and Phase 14 guide."),
    ]
    write_figure(
        "fig-00-3-index-and-query.svg",
        width,
        height,
        "Document indexing and semantic query execution",
        "Two horizontal paths show one-time document preparation and recurring query execution, with persisted embeddings, BM25 and provenance feeding the query path.",
        "".join(body),
    )


def figure_4() -> None:
    width, height = 1120, 780
    body = [
        base.header(
            width,
            "Where the neural network executes in SemanticBench-RS",
            "One local embedding model is shared by document preparation and query execution. The surrounding application is explicit software, mathematical or statistical retrieval, and persistent data.",
            right_note="Fig. 00-4",
        ),
        role_legend(40, 100),
        role_box(30, 120, 180, 46, "Next.js UI", ["search and inspection"], role="conventional", title_size=11),
        base.arrow(212, 143, 228, 143),
        role_box(230, 120, 180, 46, "Same-origin proxy", ["browser to API"], role="conventional", title_size=11),
        base.arrow(412, 143, 428, 143),
        role_box(430, 120, 250, 46, "Axum REST API", ["search, info, documents"], role="conventional", title_size=11),
        base.rect(30, 195, 380, 540, fill="#fbfcfc", stroke="#cfdbd3", radius=10, stroke_width=1.1),
        base.text(50, 220, "Document preparation", size=14, weight="700"),
        base.text(50, 240, "Startup, rebuild or incremental update", size=10.2, fill=base.MUTED),
        role_box(50, 252, 340, 50, "Source documents", ["read-only; normalized"], role="data"),
        base.arrow(220, 304, 220, 316),
        role_box(50, 318, 340, 50, "Discovery and SHA-256", ["identity and inclusion rules"], role="conventional"),
        base.arrow(220, 370, 220, 382),
        role_box(50, 384, 340, 50, "Chunking and context", ["heading-aware; optional tail"], role="conventional"),
        base.arrow(220, 436, 220, 448),
        role_box(50, 450, 340, 64, "Document embedding", ["Candle; 384-d vectors"], role="neural"),
        base.arrow(220, 516, 220, 528),
        role_box(50, 530, 340, 66, "Persistent indexes", ["documents, passages, embeddings, BM25, provenance"], role="data", title_size=11),
        base.rect(740, 195, 380, 540, fill="#fbfcfc", stroke="#cfdbd3", radius=10, stroke_width=1.1),
        base.text(760, 220, "Query execution", size=14, weight="700"),
        base.text(760, 240, "Recurring user request; no document re-embedding", size=10.2, fill=base.MUTED),
        role_box(760, 252, 340, 50, "User query", ["natural language or exact identifier"], role="data"),
        base.arrow(930, 304, 930, 448),
        role_box(760, 450, 340, 64, "Query embedding", ["Candle; same model and pipeline"], role="neural"),
        base.arrow(930, 516, 930, 528),
        role_box(760, 530, 340, 64, "Retrieval", ["cosine + BM25 + exact identifier constraint"], role="math"),
        base.arrow(930, 596, 930, 600),
        role_box(760, 600, 340, 50, "Hybrid RRF", ["k=60; hard exact-identifier constraint"], role="conventional"),
        base.arrow(930, 652, 930, 664),
        role_box(760, 664, 340, 56, "Ranked results", ["source text, scores, provenance"], role="data"),
        role_box(420, 300, 260, 70, "One local embedding model", ["Candle BERT encoder", "CPU float32; document and query calls"], role="neural", title_size=11),
        role_box(420, 390, 260, 50, "Model files", ["Hugging Face Hub; pinned revision"], role="data"),
        base.arrow(550, 443, 550, 372),
        base.arrow(430, 350, 400, 450, color=NEURAL),
        base.arrow(670, 350, 750, 450, color=NEURAL),
        base.line(390, 562, 760, 562, stroke=base.MUTED, width=1.2, dash="4 4"),
        base.text(420, 554, "stored representations", size=9.2, fill=base.MUTED),
        base.footer(width, height, "Source: backend/src/lib.rs, src/search.rs, src/bm25.rs, src/hybrid.rs, src/api/mod.rs; docs/ARCHITECTURE.md."),
    ]
    write_figure(
        "fig-00-4-semanticbench-architecture.svg",
        width,
        height,
        "SemanticBench-RS architecture with neural inference distinguished",
        "Architecture diagram showing the UI, API, document preparation, one local Candle embedding model shared by document and query calls, persistent indexes, semantic and BM25 retrieval, exact identifiers, hybrid RRF and provenance.",
        "".join(body),
    )


def figure_5() -> None:
    benchmark = base.load_json(BENCHMARK_PATH)
    s2 = next(item for item in benchmark["scenarios"] if item["id"] == "S2")
    width, height = 1120, 960
    body = [
        base.header(
            width,
            "Reducing unnecessary inference through persistence and incremental indexing",
            "Unchanged compatible work is reused; changed documents are regenerated; BM25 is reconstructed from the current passage collection; validation and publication remain explicit.",
            right_note="Fig. 00-5",
        ),
        role_legend(40, 100),
        role_box(30, 135, 300, 60, "Previous schema-3 index", ["catalog, passages, embeddings, BM25"], role="data", title_size=11),
        role_box(30, 220, 300, 60, "Current source", ["read the live collection"], role="data"),
        base.arrow(180, 282, 180, 312),
        role_box(30, 315, 380, 64, "Fingerprints and change plan", ["unchanged / added / modified / deleted / renamed"], role="conventional", title_size=11),
        base.line(330, 165, 400, 165, stroke=base.MUTED, width=1.2)
        + base.line(400, 165, 400, 347, stroke=base.MUTED, width=1.2)
        + base.arrow(400, 347, 382, 347, color=base.MUTED),
        callout(
            700,
            135,
            380,
            "Compatibility gate",
            [
                "Model, tokenizer, schema, chunking, context, BM25 or catalog version must match.",
                "A corrupt or incomplete previous candidate is rejected.",
                "Fallback: complete rebuild; no unsafe embedding reuse.",
            ],
        ),
        role_box(30, 410, 220, 56, "Unchanged", ["reuse passages"], role="data"),
        role_box(300, 410, 300, 56, "Changed / added / renamed", ["plan new passages"], role="conventional", title_size=11),
        role_box(640, 410, 180, 56, "Deleted", ["remove"], role="data"),
        base.arrow(180, 382, 180, 408),
        base.arrow(450, 382, 450, 408),
        base.arrow(730, 382, 730, 408),
        base.arrow(140, 468, 140, 498),
        base.arrow(450, 468, 450, 498),
        role_box(30, 500, 300, 64, "Reuse compatible work", ["passages and embeddings from the previous index"], role="data", title_size=11),
        role_box(360, 500, 300, 64, "Regenerate changed work", ["prepare passages; embed only changed inputs"], role="neural", title_size=11),
        role_box(690, 500, 300, 56, "Remove old documents", ["from the new collection"], role="conventional", title_size=11),
        base.arrow(730, 468, 730, 498),
        role_box(30, 620, 600, 60, "New semantic passage collection", ["current documents, passages, embeddings and provenance"], role="data", title_size=11),
        role_box(690, 620, 330, 60, "Reconstruct BM25", ["collection-wide statistics change"], role="math"),
        base.arrow(180, 566, 180, 618),
        base.arrow(510, 566, 510, 618),
        base.arrow(630, 650, 688, 650),
        base.arrow(855, 682, 855, 708),
        base.line(330, 682, 330, 698, stroke=base.MUTED, width=1.2)
        + base.line(330, 698, 805, 698, stroke=base.MUTED, width=1.2)
        + base.arrow(805, 698, 805, 708, color=base.MUTED),
        role_box(690, 710, 330, 60, "Validate candidate", ["integrity check and live source reread"], role="conventional", title_size=11),
        base.arrow(855, 772, 855, 798),
        role_box(690, 800, 330, 58, "Publish new generation", ["atomic current pointer"], role="data"),
        callout(
            30,
            700,
            600,
            "Measured small example (Phase 14 S2)",
            [
                f"20 documents; 1 modified. Embeddings reused: {s2['embeddings']['reused']} of {s2['embeddings']['total']} ({s2['embeddings']['reuse_percentage']:.2f}%).",
                f"Complete rebuild {s2['complete_rebuild']['total_ms']:.2f} ms; incremental update {s2['incremental']['total_ms']:.2f} ms; speedup {s2['speedup']:.2f}×.",
                "Passage reuse, embedding reuse and total application time reduction are different quantities.",
            ],
        ),
        callout(
            30,
            820,
            600,
            "Illustrative large example (not a measurement)",
            [
                "1,000 documents; one changed. Under compatible passage-count assumptions, most embeddings may be reusable.",
                "Potentially ~99.9% of documents unchanged, but that is not the same as total application time reduction.",
                "BM25, source preparation, model loading, planning, validation and publication still run.",
            ],
        ),
        base.footer(width, height, "Measured values: benchmarks/chapter-14-incremental-indexing.json, S2. The 1,000-document example is illustrative."),
    ]
    write_figure(
        "fig-00-5-reuse-and-incremental.svg",
        width,
        height,
        "Reducing unnecessary inference through persistence and incremental indexing",
        "Previous and current collections are compared; unchanged compatible passages and embeddings are reused, changed ones regenerated, BM25 reconstructed and the candidate validated before publication.",
        "".join(body),
    )


def figure_6() -> None:
    width, height = 1000, 650
    body = [
        base.header(
            width,
            "Two different uses of AI in one project",
            "Development-time AI assistance is not a runtime dependency. The deployed application still executes the local embedding model itself.",
            right_note="Fig. 00-6",
        ),
        role_legend(40, 100),
        base.rect(30, 138, 455, 400, fill="#fbfcfc", stroke="#cfdbd3", radius=10, stroke_width=1.2),
        base.text(50, 166, "AI-assisted software development", size=15, weight="700"),
        base.text(50, 187, "Occurs while designing and building the project.", size=10.5, fill=base.MUTED),
        role_box(50, 210, 415, 64, "Human direction", ["objectives, scope, acceptance criteria, review"], role="conventional"),
        base.arrow(257, 276, 257, 296),
        role_box(50, 300, 415, 86, "AI coding assistants", ["development-time AI; code, tests, docs, experiments"], role="neural"),
        base.arrow(257, 388, 257, 408),
        role_box(50, 412, 415, 74, "Repository evidence", ["commits, prompts, benchmarks, white papers"], role="data"),
        base.rect(515, 138, 455, 400, fill="#fbfcfc", stroke="#cfdbd3", radius=10, stroke_width=1.2),
        base.text(535, 166, "AI-powered application behavior", size=15, weight="700"),
        base.text(535, 187, "Occurs when a user runs the completed application.", size=10.5, fill=base.MUTED),
        role_box(535, 210, 415, 58, "User query", ["natural language or exact identifier"], role="data"),
        base.arrow(742, 270, 742, 290),
        role_box(535, 294, 415, 64, "Application", ["API, retrieval, provenance, persistence"], role="conventional"),
        base.arrow(742, 360, 742, 380),
        role_box(535, 384, 415, 68, "Local embedding model", ["Candle; 384-d"], role="neural"),
        base.arrow(742, 454, 742, 474),
        role_box(535, 478, 415, 50, "Retrieval and results", ["semantic, BM25, hybrid, provenance"], role="math", title_size=11),
        base.text(40, 566, "The development assistant is not required for the finished application to run. Its prompts and outputs are retained as project history, not as a runtime service.", size=10.7, fill=base.MUTED),
        base.text(40, 586, "The runtime embedding model is a pretrained network distributed as model files. Using AI during development does not imply that the application calls a hosted language model at runtime.", size=10.7, fill=base.MUTED),
        base.footer(width, height, "Source: prompts/, README.md, docs/ARCHITECTURE.md and docs/14-incremental-document-indexing.md."),
    ]
    write_figure(
        "fig-00-6-development-vs-runtime-ai.svg",
        width,
        height,
        "AI-assisted development versus AI-powered application execution",
        "Two panels separate development-time AI coding assistance from the runtime embedding model used by the completed application.",
        "".join(body),
    )


def figure_7() -> None:
    width, height = 1000, 650
    body = [
        base.header(
            width,
            "Three complementary learning paths",
            "Build the implementation, reproduce it with preserved prompts and investigate it with experiments. The paths share one codebase and evidence record.",
            right_note="Fig. 00-7",
        ),
        base.rect(30, 130, 300, 170, fill="#f3f7f4", stroke="#2f6f4e", radius=10, stroke_width=1.3),
        base.text(180, 166, "Learn by building", size=16, weight="700", anchor="middle", fill="#2f6f4e"),
        base.text(180, 194, "Tutorials, standalone examples,", size=10.5, anchor="middle"),
        base.text(180, 214, "implementation guides and commands.", size=10.5, anchor="middle"),
        base.text(180, 244, "Chapters 01–08, Phases 09–14", size=10.2, anchor="middle", fill=base.MUTED),
        base.rect(350, 130, 300, 170, fill="#f3f0fa", stroke=NEURAL, radius=10, stroke_width=1.3),
        base.text(500, 166, "Learn with AI", size=16, weight="700", anchor="middle", fill=NEURAL),
        base.text(500, 194, "Preserved prompts, sequential", size=10.5, anchor="middle"),
        base.text(500, 214, "phases and verification criteria.", size=10.5, anchor="middle"),
        base.text(500, 244, "Prompts 00a, 09–14", size=10.2, anchor="middle", fill=base.MUTED),
        base.rect(670, 130, 300, 170, fill="#f3f6fb", stroke=CONVENTIONAL, radius=10, stroke_width=1.3),
        base.text(820, 166, "Learn through research", size=16, weight="700", anchor="middle", fill=CONVENTIONAL),
        base.text(820, 194, "White papers, datasets, metrics,", size=10.5, anchor="middle"),
        base.text(820, 214, "negative findings and artifacts.", size=10.5, anchor="middle"),
        base.text(820, 244, "Papers 00, 02–04", size=10.2, anchor="middle", fill=base.MUTED),
        base.rect(215, 316, 570, 50, fill="#fbf3e3", stroke=DATA, radius=8, stroke_width=1.2),
        base.text(500, 347, "SemanticBench-RS: shared code, public data and committed evidence", size=12, weight="700", anchor="middle", fill=DATA),
    ]
    labels = ["Architecture", "Implementation", "Experiments", "Research docs", "Verification", "Refinement"]
    for index, label in enumerate(labels):
        x = 60 + index * 150
        body.append(base.rect(x, 447, 130, 52, fill="#f4f7f9", stroke="#9eb0a6", radius=7, stroke_width=1.1))
        body.append(base.text(x + 65, 478, label, size=11.2, weight="700", anchor="middle"))
        if index < len(labels) - 1:
            body.append(base.arrow(x + 132, 473, x + 148, 473))
    # Feedback loop from refinement back to architecture.
    body.append(base.line(955, 500, 955, 548, stroke=base.MUTED, width=1.1))
    body.append(base.line(955, 548, 60, 548, stroke=base.MUTED, width=1.1))
    body.append(base.arrow(60, 548, 60, 502, color=base.MUTED))
    body.append(base.text(505, 542, "verification and refinement feed the next decision", size=9.5, fill=base.MUTED, anchor="middle"))
    body.append(base.footer(width, height, "Source: README.md, tutorial/README.md and docs/whitepapers/README.md."))
    write_figure(
        "fig-00-7-learning-paths.svg",
        width,
        height,
        "Three complementary learning paths and the research feedback loop",
        "Build, AI-prompt and research paths share the same SemanticBench-RS code, public data and evidence record; architecture, implementation, experiments, research documentation, verification and refinement form a loop.",
        "".join(body),
    )


def main() -> None:
    sources = base.load_json(SOURCES_PATH)
    assert sources["paper"] == "00"
    figure_1()
    figure_2()
    figure_3()
    figure_4()
    figure_5()
    figure_6()
    figure_7()
    print("Generated seven Paper 00 SVG figures in", CHART_DIR)


if __name__ == "__main__":
    main()
