#!/usr/bin/env python3
"""Generate the SVG figures used by the Phase 12A (Paper 03) white paper.

Inputs:
  * benchmarks/chapter-12-persistence.json
  * benchmarks/chapter-12-raw/evaluate-persistence-public.json (not needed directly)
  * docs/whitepapers/charts/phase12-historical.json

The script uses only the Python standard library and the shared SVG helpers
from generate_contextual_enrichment_charts.py. It does not read private source
content. Paper 04 chart files are not overwritten.
"""
from __future__ import annotations

import math
from pathlib import Path

import generate_contextual_enrichment_charts as base

ROOT = Path(__file__).resolve().parents[3]
CHART_DIR = Path(__file__).resolve().parent
ARTIFACT_PATH = ROOT / "benchmarks" / "chapter-12-persistence.json"
HISTORICAL_PATH = CHART_DIR / "phase12-historical.json"


def load_artifact() -> dict:
    return base.load_json(ARTIFACT_PATH)


def by_id(entries, wanted):
    return next(entry for entry in entries if entry["id"] == wanted)


def build_figure_1() -> None:
    width, height = 1000, 650
    body = [
        base.header(
            width,
            "Local information retrieval: one-time build and recurring startup/query work",
            "Persistence removes document embedding and index construction from a warm startup; it does not remove source validation, model loading or query inference.",
            right_note="Fig. 03-1",
        ),
        base.text(40, 108, "One-time build path", size=14, weight="700", fill=base.CONFIG_COLORS["A"]),
        base.text(40, 278, "Recurring startup path", size=14, weight="700", fill=base.SEMANTIC),
        base.text(40, 448, "Recurring query path", size=14, weight="700", fill=base.HYBRID),
    ]
    top = [
        ("Source .md/.txt", ["read-only tree"]),
        ("Discovery", ["paths; exclusions"]),
        ("Read / normalize", ["UTF-8; line starts"]),
        ("Source fingerprint", ["SHA-256"]),
        ("Heading chunking", ["passages; provenance"]),
        ("Embeddings", ["Candle MiniLM"]),
        ("Persist generation", ["documents; passages;", "BM25; embeddings"]),
    ]
    boxes = []
    for index, (title, lines) in enumerate(top):
        x = 25 + index * 140
        body.append(base.panel_box(x, 125, 125, 66, title, lines, fill="#f4f8f5"))
        if index:
            body.append(base.arrow(x - 13, 158, x - 2, 158))
        boxes.append(x)
    # Persist generation feeds the startup cache probe.
    body.append(base.arrow(925, 195, 390, 295, color=base.SEMANTIC))
    body.append(base.text(705, 235, "published generation + current pointer", size=9.8, fill=base.SEMANTIC, anchor="middle"))
    startup = [
        ("Source", ["validate live tree"]),
        ("Source fingerprint", ["content identity"]),
        ("Cache probe", ["compatibility + index ID"]),
        ("Validate / load", ["pointer; manifest; checksums"]),
        ("Model load", ["query inference remains"]),
        ("Search ready", ["API + frontend"]),
    ]
    for index, (title, lines) in enumerate(startup):
        x = 25 + index * 165
        body.append(base.panel_box(x, 295, 150, 66, title, lines, fill="#edf6f0"))
        if index:
            body.append(base.arrow(x - 17, 328, x - 2, 328))
    body.append(base.arrow(410, 361, 925, 365, color=base.MUTED, width=1.2))
    body.append(base.text(675, 382, "warm load avoids document embeddings and index construction", size=9.8, fill=base.MUTED, anchor="middle"))
    query = [
        ("Query", ["user question; top-K"]),
        ("Query embedding / BM25", ["query encoder; lexical terms"]),
        ("Hybrid RRF", ["k=60; exact identifier map"]),
        ("Ranked passages", ["source text + provenance"]),
    ]
    for index, (title, lines) in enumerate(query):
        x = 125 + index * 210
        body.append(base.panel_box(x, 455, 190, 66, title, lines, fill="#f1f2f8"))
        if index:
            body.append(base.arrow(x - 22, 488, x - 2, 488))
    body.append(base.text(40, 565, "The source fingerprint is recomputed on every startup because the live source must be validated.", size=10.5, fill=base.MUTED))
    body.append(base.text(40, 585, "A cache-only startup refuses a missing, stale, incompatible or corrupt cache; auto may build; rebuild deliberately ignores a compatible cache.", size=10.5, fill=base.MUTED))
    body.append(base.footer(width, height, "Source: docs/12-persistent-directory-indexes-and-performance.md; Phase 12 implementation and harness."))
    base.write_svg(
        "fig-03-1-local-ir-pipeline.svg",
        width,
        height,
        "Local information retrieval build, startup and query pipeline",
        "Diagram of the one-time index build path, the recurring persisted-index startup path and the recurring query path.",
        "".join(body),
    )


def build_figure_2(artifact: dict) -> None:
    historical = base.load_json(HISTORICAL_PATH)
    private_base = by_id(artifact["baseline_profiling"]["private"]["configurations"], "heading-128-0")
    private_fixed_base = by_id(artifact["baseline_profiling"]["private"]["configurations"], "fixed-128-0")
    private_opt = artifact["optimization_results"]["heading_chunking"]["private_profile"]
    public_base = by_id(artifact["baseline_profiling"]["public"]["configurations"], "heading-128-0")
    public_fixed_base = by_id(artifact["baseline_profiling"]["public"]["configurations"], "fixed-128-0")
    public_opt = artifact["optimization_results"]["heading_chunking"]["public_profile"]
    width, height = 1000, 620
    body = [
        base.header(
            width,
            "Heading-aware chunking: historical, baseline and optimized",
            "The Phase 12 optimization preserves passage boundaries; the controlled comparison is Phase 12 baseline to optimized.",
            right_note="Fig. 03-2",
        ),
        base.simple_bar_panel(
            30,
            100,
            450,
            390,
            "Private 1,126-document tree (seconds)",
            ["Phase 11\nhistorical", "Phase 12\nbaseline", "Phase 12\noptimized", "Fixed\nbaseline", "Fixed\nafter"],
            [
                historical["chunking_only_ms"]["heading"] / 1000.0,
                private_base["chunking"]["wall_ms"] / 1000.0,
                private_opt["optimized"]["wall_ms"] / 1000.0,
                private_fixed_base["chunking"]["wall_ms"] / 1000.0,
                private_opt["fixed_optimized"]["wall_ms"] / 1000.0,
            ],
            ["#c17a2e", "#8b9a91", "#1f4d3a", "#6c7d73", "#b5b5b5"],
            y_max=260,
            y_ticks=[0, 65, 130, 195, 260],
            value_format="{:.1f}",
        ),
        base.simple_bar_panel(
            500,
            100,
            470,
            390,
            "Public 10-document tree (milliseconds)",
            ["Phase 12\nbaseline", "Phase 12\noptimized", "Fixed\nbaseline", "Fixed\nafter"],
            [
                public_base["chunking"]["wall_ms"],
                public_opt["optimized"]["wall_ms"],
                public_fixed_base["chunking"]["wall_ms"],
                public_opt["fixed_optimized"]["wall_ms"],
            ],
            ["#8b9a91", "#1f4d8a", "#6c7d73", "#b5b5b5"],
            y_max=110,
            y_ticks=[0, 27.5, 55, 82.5, 110],
            value_format="{:.1f}",
        ),
        base.text(40, 522, "Private: historical heading 232,810.4 ms, Phase 12 baseline 246,290.03 ms, optimized 16,148.89 ms; fixed path about 11.6 s -> 11.1 s.", size=10.0, fill=base.MUTED),
        base.text(40, 542, "Public: heading 96.06 ms -> 65.80 ms; fixed 57.74 ms -> 58.38 ms. Public full pipeline remained embedding-dominated (3,747.41 -> 3,818.91 ms).", size=10.0, fill=base.MUTED),
        base.text(40, 562, "Phase 11 historical and Phase 12 baseline are separate runs. The historical full-tree build was under concurrent verification load and is not a controlled comparison.", size=10.0, fill=base.MUTED),
    ]
    body.append(base.footer(width, height, "Sources: benchmarks/chapter-12-persistence.json; docs/whitepapers/charts/phase12-historical.json."))
    base.write_svg(
        "fig-03-2-chunking-optimization.svg",
        width,
        height,
        "Historical, baseline and optimized heading-aware chunking",
        "Bar charts of private and public heading-aware chunking baseline and optimized timings with fixed references.",
        "".join(body),
    )


def build_figure_3() -> None:
    width, height = 1000, 760
    body = [
        base.header(
            width,
            "Persistent index lifecycle and failure paths",
            "A cache is loaded only after identity, integrity and source validation; a failed replacement leaves the previous current pointer untouched.",
            right_note="Fig. 03-3",
        ),
    ]
    body.append(base.panel_box(30, 105, 170, 66, "Read-only source", ["live directory"]))
    body.append(base.arrow(202, 138, 238, 138))
    body.append(base.panel_box(240, 105, 190, 66, "Source fingerprint", ["SHA-256; inclusion"]))
    body.append(base.arrow(432, 138, 468, 138))
    body.append(base.panel_box(470, 105, 230, 66, "Compatibility identity", ["model; tokenizer; chunking; BM25;", "formats; source"]))
    body.append(base.arrow(702, 138, 738, 138))
    body.append(base.panel_box(740, 105, 220, 66, "Index ID + cache probe", ["auto / cache-only / rebuild"]))
    # Cache probe branches: build path (left), compatible load (middle), cache-only failure (right).
    body.append(base.arrow(760, 171, 500, 235))
    body.append(base.arrow(800, 171, 695, 235))
    body.append(base.arrow(900, 171, 887, 235, color="#b34d3a"))
    # Compatible load branch
    body.append(base.panel_box(585, 235, 220, 80, "Compatible and valid", [
        "load current generation; validate every file",
        "source + model + index ready",
    ], fill="#edf6f0"))
    body.append(base.arrow(695, 315, 695, 378))
    body.append(base.panel_box(585, 385, 375, 66, "Loaded index", ["search ready; lifecycle loaded"], fill="#edf6f0"))
    # Build branch
    body.append(base.panel_box(40, 235, 500, 80, "Missing, stale, incompatible, invalid or forced rebuild", [
        "acquire .build.lock; create .build-<nonce>-<pid>",
        "build complete bundle in a temporary generation",
    ], fill="#fbf3e7"))
    body.append(base.arrow(290, 315, 290, 378))
    body.append(base.panel_box(40, 385, 500, 88, "Validate before publication", [
        "manifest + current digest; file sizes and SHA-256",
        "document/passage references; embedding norms; BM25 consistency",
    ], fill="#fbf3e7"))
    body.append(base.arrow(290, 473, 290, 520))
    body.append(base.panel_box(40, 526, 500, 80, "Publish generation + atomic current pointer", [
        "rename generation; replace current.json; only then remove older generations",
        "failed replacement leaves the previous pointer and index intact",
    ], fill="#f1f2f8"))
    # Cache-only failure
    body.append(base.panel_box(815, 235, 145, 80, "cache-only failure", ["explicit error;", "no build"], fill="#fbeeea", stroke="#d8a59a", title_color="#8b3a2b"))
    # note
    body.append(base.text(40, 655, "Builders are locked; readers are not leased. A concurrent auto startup can retry after a generation is removed; cache-only reports the failure.", size=10.2, fill=base.MUTED))
    body.append(base.text(40, 677, "Windows pointer replacement is weaker than Unix; an interrupted replacement can leave no pointer and trigger a rebuild under auto.", size=10.2, fill=base.MUTED))
    body.append(base.text(40, 699, "The cache contains source text and embeddings. It is not a source backup, not encrypted and not a general database; filesystem permissions are the access boundary.", size=10.2, fill=base.MUTED))
    body.append(base.footer(width, height, "Source: docs/12-persistent-directory-indexes-and-performance.md; backend/src/directory_index.rs at Phase 12."))
    base.write_svg(
        "fig-03-3-index-lifecycle.svg",
        width,
        height,
        "Persistent index lifecycle and failure paths",
        "Diagram of source fingerprinting, compatibility, cache probe, build lock, temporary generation, validation, atomic publication, load and failure paths.",
        "".join(body),
    )


def log_panel(x: float, y: float, width: float, height: float, title: str, rows, *, x_min=100.0, x_max=1_000_000.0) -> str:
    parts = [base.text(x + 2, y + 16, title, size=13.5, weight="700")]
    left = x + 150
    top = y + 38
    right = x + width - 20
    bottom = y + height - 38
    plot_w = right - left
    plot_h = bottom - top

    def x_value(value: float) -> float:
        return left + (math.log10(value) - math.log10(x_min)) / (math.log10(x_max) - math.log10(x_min)) * plot_w

    for tick in [100, 1000, 10000, 100000, 1000000]:
        tx = x_value(tick)
        parts.append(base.line(tx, top, tx, bottom, stroke=base.GRID, width=1))
        parts.append(base.text(tx, bottom + 16, f"{tick:,}", size=9, fill=base.MUTED, anchor="middle"))
    parts.append(base.text((left + right) / 2, bottom + 36, "milliseconds (log scale)", size=9.5, fill=base.MUTED, anchor="middle"))
    row_h = plot_h / len(rows)
    for index, (label, cold, warm, ratio) in enumerate(rows):
        cy = top + row_h * (index + 0.5)
        parts.append(base.text(left - 10, cy - 1, label, size=10.5, fill=base.INK, anchor="end"))
        parts.append(base.text(left - 10, cy + 13, f"{ratio}", size=8.8, fill=base.MUTED, anchor="end"))
        for delta, value, color in [(-9, cold, "#8b9a91"), (7, warm, base.SEMANTIC)]:
            start = x_value(x_min)
            end = x_value(value)
            parts.append(base.rect(start, cy + delta, max(end - start, 1.5), 12, fill=color, radius=2))
            if end > right - 80:
                parts.append(base.text(end - 6, cy + delta + 10, f"{value:,.1f}", size=8.3, fill="#ffffff", anchor="end"))
            else:
                parts.append(base.text(end + 5, cy + delta + 10, f"{value:,.1f}", size=8.3, fill=base.MUTED))
    return "".join(parts)


def build_figure_4(artifact: dict) -> None:
    public = artifact["public_reproducible_results"]
    private = artifact["private_real_world_acceptance"]
    public_cold = public["scenarios"]["cold"]["elapsed_ms"]["median_ms"]
    public_warm = public["scenarios"]["warm"]["elapsed_ms"]["median_ms"]
    public_lib_cold = public["library_breakdown"]["cold"]["readiness_ms"]
    public_lib_warm = public["library_breakdown"]["warm"]["readiness_ms"]
    private_cold = private["cold"]["process_spawn_to_ready_ms"]
    private_warm = private["warm"]["process_spawn_to_ready_ms"]
    private_total_cold = private["cold"]["startup_total_ms"]
    private_total_warm = private["warm"]["startup_total_ms"]
    width, height = 1000, 590
    rows = [
        ("Public process", public_cold, public_warm, f"{public_cold/public_warm:.1f}×"),
        ("Public library", public_lib_cold, public_lib_warm, f"{public_lib_cold/public_lib_warm:.1f}×"),
        ("Private process", private_cold, private_warm, f"{private_cold/private_warm:.0f}×"),
        ("Private startup total", private_total_cold, private_total_warm, f"{private_total_cold/private_total_warm:.0f}×"),
    ]
    body = [
        base.header(
            width,
            "Cold build and warm load: process and library readiness",
            "Warm reuse removes document embedding and index construction; source validation, model loading and cache validation remain.",
            right_note="Fig. 03-4",
        ),
        base.legend(40, 105, [("Cold", "#8b9a91"), ("Warm", base.SEMANTIC)]),
        log_panel(40, 120, 920, 330, "Measured readiness", rows),
        base.text(40, 498, "Cold means a fresh application cache, not a cold filesystem cache. The OS page cache was not dropped. The public library run and the public process samples are separate measurements.", size=10.2, fill=base.MUTED),
        base.text(40, 518, "Public process: 3,818.99 ms median cold / 152.79 ms warm. Private process: 896,630 ms cold / 2,280 ms warm. Private startup total: 896,604.48 / 1,203.91 ms.", size=10.2, fill=base.MUTED),
    ]
    body.append(base.footer(width, height, "Source: benchmarks/chapter-12-persistence.json; evaluate_persistence and private acceptance."))
    base.write_svg(
        "fig-03-4-cold-warm-startup.svg",
        width,
        height,
        "Cold-build and warm-start timing comparison",
        "Log-scale horizontal bar chart of public and private process and library readiness for cold builds and warm cache loads.",
        "".join(body),
    )


def build_figure_5(artifact: dict) -> None:
    lib = artifact["public_reproducible_results"]["library_breakdown"]
    cold = lib["cold"]
    warm = lib["warm"]
    cold_index = cold["index"]
    warm_index = warm["index"]
    cold_source = cold["source_load"]["total_ms"]
    warm_source = warm["source_load"]["total_ms"]
    cold_total = cold["readiness_ms"]
    warm_total = warm["readiness_ms"]
    cold_parts = [
        ("Source load", cold_source, "#8b9a91"),
        ("Model load", cold_index["model_load_ms"], "#4e5f8a"),
        ("Passage gen", cold_index["passage_generation_ms"], "#d9a441"),
        ("Embedding", cold_index["embedding_generation_ms"], "#1f4d3a"),
        ("BM25", cold_index["bm25_index_construction_ms"], "#c17a2e"),
        ("Hybrid", cold_index["hybrid_construction_ms"], "#6d5d9a"),
        ("Persistence", cold_index["persistence_ms"], "#6c7d73"),
        ("Cache load / lookup", cold_index["cache_lookup_ms"], "#b5b5b5"),
        ("Semantic assembly", cold_index["semantic_index_assembly_ms"], "#c9d9ce"),
    ]
    warm_parts = [
        ("Source load", warm_source, "#8b9a91"),
        ("Model load", warm_index["model_load_ms"], "#4e5f8a"),
        ("Cache load / lookup", warm_index["cache_lookup_ms"], "#b5b5b5"),
        ("Hybrid", warm_index["hybrid_construction_ms"], "#6d5d9a"),
    ]
    cold_known = sum(value for _, value, _ in cold_parts)
    warm_known = sum(value for _, value, _ in warm_parts)
    cold_parts.append(("Other", max(cold_total - cold_known, 0.0), "#e2eae5"))
    warm_parts.append(("Other", max(warm_total - warm_known, 0.0), "#e2eae5"))
    width, height = 1000, 610
    body = [
        base.header(
            width,
            "Where the public startup time goes",
            "The cold build is dominated by embedding generation; the warm load is dominated by model initialization and cache validation.",
            right_note="Fig. 03-5",
        ),
        base.legend(40, 108, [(label, color) for label, _, color in cold_parts], size=10.0, item_gap=12),
    ]

    def stacked(y, total, parts, scale_max, title):
        parts_out = [base.text(40, y, title, size=13, weight="700")]
        left = 40
        top = y + 22
        right = 960
        plot_w = right - left
        cursor = left
        scale = plot_w / scale_max
        for label, value, color in parts:
            width_px = value * scale
            if width_px > 0.4:
                parts_out.append(base.rect(cursor, top, width_px, 34, fill=color, stroke="#ffffff", stroke_width=0.5, radius=2))
            if width_px > 55:
                parts_out.append(base.text(cursor + width_px / 2, top + 22, f"{value:,.1f}", size=8.8, fill="#ffffff" if color in ("#1f4d3a", "#4e5f8a", "#6d5d9a") else base.INK, anchor="middle"))
            cursor += width_px
        parts_out.append(base.text(left, top + 52, f"Total {total:,.1f} ms", size=10, fill=base.MUTED))
        parts_out.append(base.text(right, top + 52, f"scale 0–{scale_max:,.0f} ms", size=9.5, fill=base.MUTED, anchor="end"))
        return "".join(parts_out)

    body.append(stacked(145, cold_total, cold_parts, 4200, "Public cold build (library readiness)"))
    body.append(stacked(310, warm_total, warm_parts, 120, "Public warm load (library readiness)"))
    body.append(base.text(40, 510, "Cold: embedding 3,780.97 ms of 3,979.11 ms; model 123.76 ms; passage generation 46.76 ms; persistence 11.77 ms; BM25 5.02 ms.", size=10.2, fill=base.MUTED))
    body.append(base.text(40, 530, "Warm: model 101.68 ms of 107.56 ms; cache load/validation 4.25 ms; source 1.26 ms; hybrid 0.34 ms. The cold library run is separate from the three server cold samples.", size=10.2, fill=base.MUTED))
    body.append(base.footer(width, height, "Source: benchmarks/chapter-12-persistence.json; library_breakdown."))
    base.write_svg(
        "fig-03-5-startup-stages.svg",
        width,
        height,
        "Public startup processing-stage distribution",
        "Stacked timing bars of the public cold build and warm load by measured startup stage.",
        "".join(body),
    )


def build_figure_6(artifact: dict) -> None:
    public = artifact["public_reproducible_results"]["storage"]
    private = artifact["private_real_world_acceptance"]["storage"]
    width, height = 1000, 640
    body = [
        base.header(
            width,
            "Persisted storage: source size and cache components",
            "The cache is not compressed. Documents, passages and BM25 use JSON; embeddings use a versioned little-endian binary file.",
            right_note="Fig. 03-6",
        ),
        base.legend(40, 108, [("Documents", "#8b9a91"), ("Passages", "#d9a441"), ("Embeddings", "#1f4d3a"), ("BM25", "#c17a2e"), ("Metadata", "#6d5d9a")], size=10.0, item_gap=12),
    ]

    def source_bar(y, source_bytes, total_bytes, scale_max, title):
        out = [base.text(40, y, title, size=13, weight="700")]
        left = 40
        right = 960
        plot_w = right - left
        scale = plot_w / scale_max
        out.append(base.text(left, y + 18, "Source input", size=9.5, fill=base.MUTED))
        out.append(base.rect(left, y + 24, source_bytes * scale, 18, fill="#c9d9ce", radius=2))
        out.append(base.text(min(left + source_bytes * scale + 6, right - 10), y + 38, f"{source_bytes:,}", size=8.6, fill=base.MUTED))
        out.append(base.text(left, y + 64, f"Persisted cache: {total_bytes:,} bytes", size=9.5, fill=base.MUTED))
        cursor = left
        for value, color in [
            (public["documents_json_bytes"], "#8b9a91"),
            (public["passages_json_bytes"], "#d9a441"),
            (public["embeddings_bin_bytes"], "#1f4d3a"),
            (public["bm25_json_bytes"], "#c17a2e"),
            (public["metadata_bytes"], "#6d5d9a"),
        ]:
            width_px = value * scale
            out.append(base.rect(cursor, y + 70, width_px, 30, fill=color, radius=2))
            if width_px > 50:
                out.append(base.text(cursor + width_px / 2, y + 90, f"{value:,}", size=8.0, fill="#ffffff" if color == "#1f4d3a" else base.INK, anchor="middle"))
            cursor += width_px
        out.append(base.text(right, y + 118, f"scale 0–{scale_max:,} bytes", size=9.2, fill=base.MUTED, anchor="end"))
        return "".join(out)

    public_parts = public
    private_parts = private
    # Use the public component order, then the private component order.
    def persist_bar(y, data, scale_max, title):
        out = [base.text(40, y, title, size=13, weight="700")]
        left, right = 40, 960
        scale = (right - left) / scale_max
        cursor = left
        for value, color in [
            (data["documents_json_bytes"], "#8b9a91"),
            (data["passages_json_bytes"], "#d9a441"),
            (data["embeddings_bin_bytes"], "#1f4d3a"),
            (data["bm25_json_bytes"], "#c17a2e"),
            (data["metadata_bytes"], "#6d5d9a"),
        ]:
            width_px = value * scale
            out.append(base.rect(cursor, y + 15, width_px, 34, fill=color, radius=2))
            if width_px > 50:
                out.append(base.text(cursor + width_px / 2, y + 37, f"{value:,}", size=8.0, fill="#ffffff" if color == "#1f4d3a" else base.INK, anchor="middle"))
            cursor += width_px
        out.append(base.text(left, y + 64, f"Total persisted: {data['total_bytes']:,} bytes ({data['total_bytes']/data['source_collection_bytes']:.1f}× source)", size=9.5, fill=base.MUTED))
        out.append(base.text(right, y + 64, f"scale 0–{scale_max:,} bytes", size=9.2, fill=base.MUTED, anchor="end"))
        return "".join(out)

    body.append(base.text(40, 145, "Public 10-document collection", size=13, weight="700"))
    body.append(base.text(40, 163, f"Source 28,325 bytes; cache {public['total_bytes']:,} bytes ({public['total_bytes']/public['source_collection_bytes']:.1f}× source)", size=9.5, fill=base.MUTED))
    body.append(persist_bar(188, public_parts, 300000, "Persisted cache components"))
    body.append(base.text(40, 300, "Private 1,126-document collection", size=13, weight="700"))
    body.append(base.text(40, 318, f"Source 6,120,020 bytes; cache {private['total_bytes']:,} bytes ({private['total_bytes']/private['source_collection_bytes']:.1f}× source), 19,369 passages", size=9.5, fill=base.MUTED))
    body.append(persist_bar(343, private_parts, 75000000, "Persisted cache components"))
    body.append(base.text(40, 520, "Embedding vectors are 384-dimensional f32 values. Raw vector bytes: 105,984 public / 29,750,784 private; the embedding file adds a 24-byte header.", size=10.2, fill=base.MUTED))
    body.append(base.text(40, 540, "The cache is uncompressed. It is a validated local cache, not a source backup, and no eviction or quota policy was implemented in Phase 12.", size=10.2, fill=base.MUTED))
    body.append(base.footer(width, height, "Source: benchmarks/chapter-12-persistence.json; public and private storage."))
    base.write_svg(
        "fig-03-6-storage-footprint.svg",
        width,
        height,
        "Persisted storage footprint",
        "Stacked bars of public and private persisted cache components, with source collection size and embedding-vector context.",
        "".join(body),
    )


def build_figure_7(artifact: dict) -> None:
    width, height = 1000, 650
    parity = artifact["retrieval_parity"]
    reg = artifact["regression_checks"]
    private = parity["private"]
    rows = [
        ("Public chunk snapshot", "Pass", "N/A", "Pass", "N/A", "5 configurations byte-equivalent"),
        ("Public fresh/loaded", "Pass", "Pass", "Pass", "Pass", "11 persistence tests + structures"),
        ("Public cross-process", "Pass", "Pass", "Pass", "Pass", "4-query demonstration child"),
        ("Phase 9 regression", "Pass", "Pass", "Pass", "Pass", f"{reg['phase_9']['difference_count']} non-timing differences"),
        ("Phase 11 regression", "Pass", "Pass", "Pass", "Pass", "5 semantic_index_json_bytes +47 bytes"),
        ("Private cold/warm", "Pass", "Pass", "Pass", "Pass", "PRIVATE-Q001..PRIVATE-Q006; 6/6 provenance"),
        ("Private identifier checks", "Pass", "Pass", "Pass", "Pass", "PRIVATE-ID-001 found; CAL-002 absent"),
        ("Private Phase 11 tops", "Pass", "Pass", "Partial", "N/A", "paths 6/6; headings 5/6"),
    ]
    body = [
        base.header(
            width,
            "Retrieval correctness verification",
            "A faster cache is acceptable only when its passages, rankings, provenance and identifier outcomes match the intended behavior.",
            right_note="Fig. 03-7",
        ),
    ]
    left, top = 40, 120
    col_widths = [170, 110, 110, 110, 110, 300]
    col_labels = ["Check", "Counts/identity", "Rankings/scores", "Provenance", "Identifiers", "Observed result"]
    x_positions = [left]
    for width_ in col_widths[:-1]:
        x_positions.append(x_positions[-1] + width_)
    body.append(base.rect(left, top, sum(col_widths), 36, fill="#eef4f0", radius=4))
    for x, label in zip(x_positions, col_labels):
        body.append(base.text(x + 8, top + 23, label, size=10.5, weight="700"))
    row_y = top + 36
    row_h = 48
    for index, row in enumerate(rows):
        y = row_y + index * row_h
        if index % 2 == 0:
            body.append(base.rect(left, y, sum(col_widths), row_h, fill="#f7faf8", radius=3))
        for col, value in enumerate(row):
            x = x_positions[col]
            color = "#203028"
            if value == "Pass":
                color = "#2f6f4e"
            elif value == "Partial":
                color = "#9a5a16"
            elif value == "N/A":
                color = "#8a9a91"
            body.append(base.text(x + 8, y + 29, value, size=9.6, fill=color, weight="600" if col > 0 else "400"))
    body.append(base.text(40, 555, "The only non-timing difference in the historical regressions is the +47-byte semantic-index fingerprint representation (fnv1a64 to sha256); retrieval, rankings, counts and query results are unchanged.", size=10.2, fill=base.MUTED))
    body.append(base.text(40, 575, "The private acceptance is sanitized and not independently reproducible. It uses PRIVATE-Q001..PRIVATE-Q006 labels and aggregate signatures; no private query text or paths are published.", size=10.2, fill=base.MUTED))
    body.append(base.footer(width, height, "Sources: benchmarks/chapter-12-persistence.json; benchmarks/chapter-12-raw/regression-*.json."))
    base.write_svg(
        "fig-03-7-retrieval-correctness.svg",
        width,
        height,
        "Retrieval correctness verification matrix",
        "Verification matrix of public snapshot, persistence, cross-process, historical regression and sanitized private parity checks.",
        "".join(body),
    )


def main() -> None:
    artifact = load_artifact()
    build_figure_1()
    build_figure_2(artifact)
    build_figure_3()
    build_figure_4(artifact)
    build_figure_5(artifact)
    build_figure_6(artifact)
    build_figure_7(artifact)
    print("Wrote figures 03-1 through 03-7 to", CHART_DIR)


if __name__ == "__main__":
    main()
