#!/usr/bin/env python3
"""Generate the SVG figures for Paper 05 (Phase 14A).

The measured charts read the committed Phase 14 benchmark directly. The
architecture, classification and publication figures are explanatory diagrams.
Only the Python standard library and the shared SVG helpers are used. The
script never reads private source content and never overwrites a historical
benchmark artifact.
"""
from __future__ import annotations

import math
from pathlib import Path
from typing import Sequence

import generate_contextual_enrichment_charts as base
import generate_paper00_diagrams as roles

ROOT = Path(__file__).resolve().parents[3]
CHART_DIR = Path(__file__).resolve().parent
ARTIFACT_PATH = ROOT / "benchmarks" / "chapter-14-incremental-indexing.json"

COMPLETE = "#8b9a91"
INCREMENTAL = "#1f4d3a"
WARN = "#c17a2e"
REUSE = "#2f6f4e"
GENERATED = "#b6742c"
INK = "#203028"


def load() -> dict:
    return base.load_json(ARTIFACT_PATH)


def scenarios(data: dict) -> dict[str, dict]:
    return {entry["id"]: entry for entry in data["scenarios"]}


def fig_1() -> None:
    width, height = 1120, 660
    body = [
        base.header(
            width,
            "Complete rebuild versus incremental update: where the model runs",
            "Incremental indexing removes neural inference only for work proven reusable. Source preparation, validation and BM25 reconstruction remain.",
            right_note="Fig. 05-1",
        ),
        base.text(35, 105, "Complete rebuild", size=15, weight="700", fill=base.CONFIG_COLORS["A"]),
        roles.role_box(35, 118, 190, 64, "Current source", ["read and normalize"], role="data"),
        roles.role_box(255, 118, 190, 64, "Chunk + context", ["passages and provenance"], role="conventional"),
        roles.role_box(475, 118, 190, 64, "Embed all passages", ["Candle MiniLM; neural"], role="neural"),
        roles.role_box(695, 118, 190, 64, "Semantic + BM25", ["new collections"], role="math"),
        roles.role_box(895, 118, 190, 64, "Validate + publish", ["candidate; source reread"], role="conventional"),
        base.arrow(225, 150, 253, 150),
        base.arrow(445, 150, 473, 150),
        base.arrow(665, 150, 693, 150),
        base.arrow(885, 150, 893, 150),
        base.text(35, 222, "Incremental request", size=15, weight="700", fill=INCREMENTAL),
        roles.role_box(35, 235, 190, 64, "Current source", ["same discovered tree"], role="data"),
        roles.role_box(255, 235, 190, 64, "Fingerprints + plan", ["catalog; SHA-256; changes"], role="conventional"),
        roles.role_box(475, 235, 190, 64, "Reuse / regenerate", ["unchanged vs changed"], role="neural"),
        roles.role_box(695, 235, 190, 64, "Reconstruct BM25", ["complete current collection"], role="math"),
        roles.role_box(895, 235, 190, 64, "Validate + publish", ["source reread; pointer"], role="conventional"),
        base.arrow(225, 267, 253, 267),
        base.arrow(445, 267, 473, 267),
        base.arrow(665, 267, 693, 267),
        base.arrow(885, 267, 893, 267),
        roles.callout(
            35,
            350,
            500,
            "Neural work in the incremental lane",
            [
                "Only added, modified, incompatible or non-reusable renamed passages cross the model boundary.",
                "Unchanged passages reuse stored vectors after identity and compatibility checks.",
                "A rename can reuse vectors while regenerating passage objects and provenance.",
            ],
            role="neural",
        ),
        roles.callout(
            580,
            350,
            505,
            "Work that remains global",
            [
                "Source discovery, reading, normalization and final source revalidation.",
                "Previous-index lookup, compatibility validation and document change planning.",
                "Complete BM25 reconstruction, candidate validation, serialization and atomic publication.",
            ],
            role="conventional",
        ),
        roles.role_legend(35, 505),
        base.text(35, 560, "The complete rebuild is the correctness reference. Incremental work is accepted only when it becomes an equivalent current generation.", size=12, fill=base.MUTED),
        base.text(35, 585, "The model itself is unchanged. The optimization decides which stored vectors remain valid for the current effective semantic input.", size=12, fill=base.MUTED),
    ]
    body.append(base.footer(width, height, "Source: docs/14-incremental-document-indexing.md; backend/src/directory_index.rs; Paper 05."))
    roles.write_figure(
        "fig-05-1-rebuild-vs-incremental.svg",
        width,
        height,
        "Complete rebuild versus incremental update",
        "Explanatory architecture diagram distinguishing neural inference from deterministic processing in complete and incremental index construction.",
        "".join(body),
    )


def fig_2() -> None:
    width, height = 1120, 760
    body = [
        base.header(
            width,
            "Document change classification and reuse decisions",
            "The planner separates path-derived identity from content identity. Reuse is granted only after the document class and actual semantic input are known.",
            right_note="Fig. 05-2",
        ),
        roles.role_box(35, 120, 220, 66, "Current document", ["path, normalized text, title"], role="data"),
        roles.role_box(305, 120, 230, 66, "Same path-derived ID?", ["previous document exists?"], role="conventional"),
        roles.role_box(585, 120, 230, 66, "Content, title, path, size same?", ["unchanged vs modified"], role="conventional"),
        roles.role_box(865, 120, 220, 66, "Unchanged", ["reuse passages + embeddings"], role="data"),
        base.arrow(255, 153, 303, 153),
        base.arrow(535, 153, 583, 153),
        base.arrow(815, 153, 863, 153),
        roles.role_box(585, 250, 230, 66, "Modified", ["regenerate all passages + embeddings"], role="neural"),
        base.arrow(700, 186, 700, 248),
        base.text(712, 218, "No", size=10.3, fill=WARN),
        roles.role_box(35, 370, 220, 66, "Deleted", ["previous ID absent from current", "remove its passages"], role="data"),
        roles.role_box(305, 370, 280, 66, "Content hash unique in both catalogs?", ["one occurrence per collection"], role="conventional"),
        roles.role_box(635, 370, 210, 66, "Renamed", ["new IDs; reuse only if semantic", "input is identical"], role="neural"),
        roles.role_box(875, 370, 210, 66, "Added or ambiguous", ["generate new; duplicates", "delete-and-add"], role="neural"),
        base.arrow(430, 186, 430, 368),
        base.text(443, 300, "No: new path ID", size=10.3, fill=WARN),
        base.arrow(585, 403, 633, 403),
        base.line(500, 436, 500, 468),
        base.line(500, 468, 980, 468),
        base.arrow(980, 468, 980, 438),
        base.text(608, 455, "Yes: unique content", size=10.3, fill=INCREMENTAL),
        base.text(700, 486, "No / ambiguous", size=10.3, fill=WARN),
        base.text(35, 340, "Previous catalog entry:", size=10.3, fill=base.MUTED),
        roles.callout(
            35,
            520,
            600,
            "Conservative duplicate rule",
            [
                "quality/calibration.md and quality/calibration-copy.md have identical text under",
                "different paths. A rename involving that content is delete-and-add, not a fabricated",
                "one-to-one relationship. Document identity and provenance stay distinct.",
            ],
            role="data",
        ),
        roles.callout(
            665,
            520,
            420,
            "Fallback class",
            [
                "When no compatible schema-3 previous index exists, the plan is marked fallback.",
                "The current documents are counted as added and the previous documents as incompatible.",
                "No document-level reuse is taken; the service builds a complete schema-3 generation.",
            ],
            role="conventional",
        ),
        roles.role_legend(35, 685),
    ]
    body.append(base.footer(width, height, "Source: backend/src/incremental.rs; docs/14-incremental-document-indexing.md; backend/tests/incremental.rs."))
    roles.write_figure(
        "fig-05-2-change-classification.svg",
        width,
        height,
        "Document change classification and reuse decisions",
        "Decision diagram for unchanged, modified, renamed, added, ambiguous and fallback document classes.",
        "".join(body),
    )


def fig_3(data: dict) -> None:
    sc = scenarios(data)
    small = ["S0", "S1", "S2", "S3", "S4", "S5", "S12", "S13", "C1"]
    large = ["S6", "S7", "S8", "S9", "S10", "S11"]
    width, height = 1120, 700
    body = [
        base.header(
            width,
            "Complete-rebuild and incremental execution time by scenario",
            "Library times include source preparation, model load, validation and publication. Values are from the clean benchmark; exact values are in Table 14-1.",
            right_note="Fig. 05-3",
        ),
        base.legend(35, 104, [("Complete rebuild", COMPLETE), ("Incremental request", INCREMENTAL)], size=11),
        base.bar_panel(
            30,
            125,
            520,
            480,
            "20-document fixture (ms)",
            small,
            [
                ("Complete", COMPLETE, [sc[s]["complete_rebuild"]["total_ms"] for s in small]),
                ("Incremental", INCREMENTAL, [sc[s]["incremental"]["total_ms"] for s in small]),
            ],
            y_max=1000,
            y_ticks=[0, 250, 500, 750, 1000],
            label_values=False,
            value_format="{:.0f}",
            x_label_size=9.2,
        ),
        base.bar_panel(
            570,
            125,
            520,
            480,
            "100-document generated collection (ms)",
            large,
            [
                ("Complete", COMPLETE, [sc[s]["complete_rebuild"]["total_ms"] for s in large]),
                ("Incremental", INCREMENTAL, [sc[s]["incremental"]["total_ms"] for s in large]),
            ],
            y_max=3000,
            y_ticks=[0, 750, 1500, 2250, 3000],
            label_values=True,
            value_format="{:.0f}",
            value_size=7.4,
            x_label_size=9.2,
        ),
        base.text(35, 638, "S12 and S13 are fallback workloads. S11 is the first tested 100%-modified point where the complete rebuild is faster.", size=10.8, fill=base.MUTED),
        base.text(35, 660, "S0 is a compatible load plus no-change planning, not a new incremental build. S6-S11 are the modification-rate series.", size=10.8, fill=base.MUTED),
    ]
    body.append(base.footer(width, height, "Source: benchmarks/chapter-14-incremental-indexing.json; Paper 05 Table 14-1."))
    roles.write_figure(
        "fig-05-3-execution-time.svg",
        width,
        height,
        "Complete-rebuild and incremental execution time by scenario",
        "Grouped bar charts of complete-rebuild and incremental-request library times on the 20-document fixture and 100-document generated collection.",
        "".join(body),
    )


def fig_4(data: dict) -> None:
    sc = scenarios(data)
    points = [(1, sc["S6"]), (5, sc["S7"]), (10, sc["S8"]), (25, sc["S9"]), (50, sc["S10"]), (100, sc["S11"])]
    width, height = 1000, 660
    body = [
        base.header(
            width,
            "Speedup versus percentage of modified documents",
            "Measured points only. Adjacent points are connected by straight segments; no smooth fit and no exact crossover threshold are implied.",
            right_note="Fig. 05-4",
        )
    ]
    left, right, top, bottom = 95, 930, 135, 520
    y_max = 8.0
    for tick in [0, 1, 2, 4, 6, 8]:
        y = bottom - tick / y_max * (bottom - top)
        body.append(base.y_line(left, y, right - left))
        body.append(base.text(left - 10, y + 4, f"{tick:g}×", size=10.5, fill=base.MUTED, anchor="end"))
    body.append(base.y_line(left, bottom - 1.0 / y_max * (bottom - top), right - left, color="#b6c3b9", dash="5 4"))
    body.append(base.text(left + 6, bottom - 1.0 / y_max * (bottom - top) - 8, "1.00× parity", size=9.5, fill=base.MUTED, anchor="start"))
    path = []
    for pct, entry in points:
        x = left + pct / 100.0 * (right - left)
        y = bottom - entry["speedup"] / y_max * (bottom - top)
        path.append((pct, entry["speedup"], x, y))
    body.append(
        '<polyline points="' + " ".join(f"{x:.1f},{y:.1f}" for _pct, _sp, x, y in path) +
        '" fill="none" stroke="#1f4d3a" stroke-width="2.2" stroke-linejoin="round"/>'
    )
    for pct, speedup, x, y in path:
        body.append(base.rect(x - 4.2, y - 4.2, 8.4, 8.4, fill="#1f4d3a", radius=1.5))
        body.append(base.text(x, y - 15, f"{speedup:.2f}×", size=10.2, weight="700", fill="#1f4d3a", anchor="middle"))
        body.append(base.text(x, bottom + 22, f"{pct}%", size=10.2, fill=base.INK, anchor="middle"))
    body.append(base.text((left + right) / 2, bottom + 55, "Documents modified", size=11.5, weight="700", anchor="middle"))
    body.append(base.text(35, 95, "Speedup = complete-rebuild time / incremental time", size=11, fill=base.MUTED))
    body.append(base.text(35, 605, "S6-S11: 100-document generated collection. The measured series declines from 7.45× to 0.96×.", size=11, fill=base.MUTED))
    body.append(base.text(35, 627, "The exact crossover was not measured. A complete rebuild is slightly faster only at the 100% tested point.", size=11, fill=base.MUTED))
    body.append(base.footer(width, height, "Source: benchmarks/chapter-14-incremental-indexing.json; Paper 05 section 20."))
    roles.write_figure(
        "fig-05-4-speedup-vs-modification.svg",
        width,
        height,
        "Speedup versus percentage of modified documents",
        "Measured speedup points for the 100-document generated collection with straight segments and a parity reference.",
        "".join(body),
    )


def fig_5(data: dict) -> None:
    sc = scenarios(data)
    ids = ["S6", "S7", "S8", "S9", "S10", "S11"]
    width, height = 1000, 660
    body = [
        base.header(
            width,
            "Embedding reuse versus embedding generation by modification rate",
            "Each bar is the total embedding count of the current 100-document collection. The labels show reused and generated counts and the reuse percentage.",
            right_note="Fig. 05-5",
        ),
        base.legend(35, 102, [("Reused embeddings", REUSE), ("Generated embeddings", GENERATED)], size=11),
    ]
    left, right, top, bottom = 90, 930, 130, 520
    y_max = 220
    for tick in [0, 50, 100, 150, 200]:
        y = bottom - tick / y_max * (bottom - top)
        body.append(base.y_line(left, y, right - left))
        body.append(base.text(left - 10, y + 4, str(tick), size=10.5, fill=base.MUTED, anchor="end"))
    group_w = (right - left) / len(ids)
    for idx, sid in enumerate(ids):
        reused = sc[sid]["embeddings"]["reused"]
        generated = sc[sid]["embeddings"]["generated"]
        total = reused + generated
        center = left + group_w * (idx + 0.5)
        bar_w = 48
        x = center - bar_w / 2
        reused_h = reused / y_max * (bottom - top)
        generated_h = generated / y_max * (bottom - top)
        body.append(base.rect(x, bottom - reused_h, bar_w, reused_h, fill=REUSE, radius=1.5))
        body.append(base.rect(x, bottom - reused_h - generated_h, bar_w, generated_h, fill=GENERATED, radius=1.5))
        body.append(base.text(center, bottom + 22, f"{sid} ({sc[sid]['actual_change_percentage']:g}%)", size=9.8, fill=base.INK, anchor="middle"))
        pct = sc[sid]["embeddings"]["reuse_percentage"]
        body.append(base.text(center, bottom - reused_h - generated_h - 12, f"{reused} + {generated}", size=9.2, anchor="middle", fill=base.MUTED))
        body.append(base.text(center, bottom + 42, f"{pct:.2f}% reuse", size=9.2, anchor="middle", fill=REUSE))
    body.append(base.text((left + right) / 2, bottom + 72, "Scenario (100-document generated collection)", size=11.5, weight="700", anchor="middle"))
    body.append(base.text(35, 605, "The reuse percentage is an embedding count ratio, not a reduction in total processing time.", size=10.8, fill=base.MUTED))
    body.append(base.text(35, 627, "S6: 99 reused + 2 generated = 101 embeddings; S11: 0 reused + 200 generated. All totals are from the artifact.", size=10.8, fill=base.MUTED))
    body.append(base.footer(width, height, "Source: benchmarks/chapter-14-incremental-indexing.json; Paper 05 section 19."))
    roles.write_figure(
        "fig-05-5-embedding-reuse.svg",
        width,
        height,
        "Embedding reuse versus generation by modification rate",
        "Stacked bar chart of reused and generated embeddings for the six modification-rate scenarios of the 100-document generated collection.",
        "".join(body),
    )


def fig_6(data: dict) -> None:
    sc = scenarios(data)
    small = ["S0", "S1", "S12", "S13"]
    large = ["S6", "S11"]
    width, height = 1120, 680
    body = [
        base.header(
            width,
            "Persistence storage and cache growth",
            "Total cache includes the retained previous entry plus the new entry. The direct complete-rebuild entry is shown separately; the document catalog is a small part.",
            right_note="Fig. 05-6",
        ),
        base.legend(35, 104, [("Total cache after request", WARN), ("Direct complete-rebuild entry", COMPLETE)], size=11),
        base.bar_panel(
            30,
            125,
            520,
            470,
            "20-document fixture (bytes)",
            small,
            [
                ("Total cache", WARN, [sc[s]["cache_bytes"] for s in small]),
                ("Complete entry", COMPLETE, [sc[s]["complete_rebuild"]["storage"]["index_bytes"] for s in small]),
            ],
            y_max=500000,
            y_ticks=[0, 125000, 250000, 375000, 500000],
            label_values=False,
            value_format="{:,.0f}",
            value_size=7.6,
            x_label_size=10.2,
        ),
        base.bar_panel(
            570,
            125,
            520,
            470,
            "100-document generated collection (bytes)",
            large,
            [
                ("Total cache", WARN, [sc[s]["cache_bytes"] for s in large]),
                ("Complete entry", COMPLETE, [sc[s]["complete_rebuild"]["storage"]["index_bytes"] for s in large]),
            ],
            y_max=1000000,
            y_ticks=[0, 250000, 500000, 750000, 1000000],
            label_values=True,
            value_format="{:,.0f}",
            value_size=7.6,
            x_label_size=10.2,
        ),
        base.text(35, 628, "Base catalog sizes: 6,362 bytes (20 documents) and 29,995 bytes (100 documents). 20-document bar values are in Table 14-5.", size=10.5, fill=base.MUTED),
        base.text(35, 650, "The old source-identity entry is retained. There is no automatic eviction or quota policy in Phase 14.", size=10.5, fill=base.MUTED),
    ]
    body.append(base.footer(width, height, "Source: benchmarks/chapter-14-incremental-indexing.json; Paper 05 Table 14-5."))
    roles.write_figure(
        "fig-05-6-storage-growth.svg",
        width,
        height,
        "Persistence storage and cache growth",
        "Bar charts of total cache bytes and direct complete-rebuild entry bytes for representative 20-document and 100-document scenarios.",
        "".join(body),
    )


def fig_7() -> None:
    width, height = 1120, 690
    body = [
        base.header(
            width,
            "Candidate validation and publication lifecycle",
            "A candidate is serialized, validated and held against a final source reread before the current pointer changes. Failure preserves the prior generation.",
            right_note="Fig. 05-7",
        ),
        roles.role_box(35, 125, 200, 70, "Validated snapshot", ["corpus + fingerprint", "earlier in the run"], role="data"),
        roles.role_box(270, 125, 200, 70, "Candidate .build-*", ["documents, passages,", "catalog, embeddings, BM25"], role="data"),
        roles.role_box(505, 125, 200, 70, "Serialize", ["manifest, file records,", "operation metadata"], role="conventional"),
        roles.role_box(740, 125, 210, 70, "Validate candidate", ["load, checksums, formats,", "passage provenance, vectors"], role="conventional"),
        base.arrow(235, 160, 268, 160),
        base.arrow(470, 160, 503, 160),
        base.arrow(705, 160, 738, 160),
        roles.role_box(740, 290, 210, 70, "Re-read live source", ["immediately before publication"], role="conventional"),
        base.arrow(845, 195, 845, 288),
        roles.role_box(505, 460, 250, 70, "Pass", ["rename candidate to generation", "write atomic current pointer"], role="data"),
        roles.role_box(790, 460, 250, 70, "Fail", ["delete candidate", "keep previous pointer and generation"], role="conventional"),
        base.arrow(810, 360, 660, 458, color=INCREMENTAL),
        base.arrow(900, 360, 902, 458, color=WARN),
        roles.callout(
            35,
            245,
            420,
            "Correctness guarantee",
            [
                "Validation uses the same checks as a persisted load.",
                "The source is read again and compared with the snapshot used to build.",
                "A detected mutation makes the candidate unpublishable.",
            ],
            role="conventional",
        ),
        roles.callout(
            35,
            390,
            420,
            "Explicit non-guarantee",
            [
                "There is still a small race between the final reread and the pointer write.",
                "The implementation has no filesystem snapshot isolation and no reader lease.",
                "Concurrent external mutations can be detected only when observed by the reread.",
            ],
            role="data",
        ),
        roles.role_legend(35, 575),
        base.text(35, 615, "The previous current pointer remains the last-valid generation when a candidate is rejected or publication fails.", size=11.5, fill=base.MUTED),
        base.text(35, 638, "The build lock and abandoned-artifact cleanup belong to the Phase 12 persistence lifecycle and are preserved by Phase 14.", size=11.5, fill=base.MUTED),
    ]
    body.append(base.footer(width, height, "Source: backend/src/directory_index.rs; backend/src/source.rs; Paper 05 section 15."))
    roles.write_figure(
        "fig-05-7-validation-lifecycle.svg",
        width,
        height,
        "Candidate validation and publication lifecycle",
        "Diagram of candidate serialization, validation, final source reread and pass/fail publication paths.",
        "".join(body),
    )


def fig_8(data: dict) -> None:
    sc = scenarios(data)
    ids = ["S12", "S13"]
    width, height = 1000, 620
    body = [
        base.header(
            width,
            "Incompatible and corrupt candidate fallback overhead",
            "A fallback is a correctness path, not a performance optimization. The incremental request probes unsafe state and then performs a complete rebuild.",
            right_note="Fig. 05-8",
        ),
        base.legend(35, 104, [("Direct complete rebuild", COMPLETE), ("Incremental request → fallback", WARN)], size=11),
        base.bar_panel(
            35,
            125,
            920,
            390,
            "Execution time (ms)",
            ids,
            [
                ("Complete", COMPLETE, [sc[s]["complete_rebuild"]["total_ms"] for s in ids]),
                ("Fallback", WARN, [sc[s]["incremental"]["total_ms"] for s in ids]),
            ],
            y_max=1000,
            y_ticks=[0, 250, 500, 750, 1000],
            label_values=True,
            value_format="{:.1f}",
            value_size=8.2,
            x_label_size=11,
        ),
        base.text(35, 548, "S12: 946.70 ms fallback vs 869.15 ms complete (0.92×). S13: 882.48 ms vs 805.49 ms (0.91×).", size=11, fill=base.MUTED),
        base.text(35, 570, "The measured overhead is 77.54 ms (S12) and 76.98 ms (S13). The exact overhead depends on cache state, OS and machine.", size=11, fill=base.MUTED),
    ]
    body.append(base.footer(width, height, "Source: benchmarks/chapter-14-incremental-indexing.json; Paper 05 section 22."))
    roles.write_figure(
        "fig-05-8-fallback-overhead.svg",
        width,
        height,
        "Incompatible and corrupt candidate fallback overhead",
        "Bar chart comparing direct complete rebuild with the slower incremental request that falls back to a complete rebuild for S12 and S13.",
        "".join(body),
    )


def fig_9(data: dict) -> None:
    width, height = 1120, 900
    sc = scenarios(data)
    max_diff = max(entry["correctness"]["embedding_max_abs_difference"] for entry in data["scenarios"])
    tolerance = data["scenarios"][0]["correctness"]["embedding_tolerance"]
    body = [
        base.header(
            width,
            "Retrieval correctness and numerical tolerance summary",
            "Structural equality is exact; embedding values are compared within a configured tolerance; query rankings are compared under method-specific score tolerances.",
            right_note="Fig. 05-9",
        ),
        base.rect(35, 118, 300, 150, fill="#eef6f0", stroke=REUSE, radius=9, stroke_width=1.4),
        base.text(185, 165, "15 / 15", size=42, weight="700", fill=REUSE, anchor="middle"),
        base.text(185, 205, "scenarios with", size=13, anchor="middle"),
        base.text(185, 225, "correctness.all_equal = true", size=13, anchor="middle"),
        base.text(185, 250, "Index IDs equal: 15 / 15", size=11.5, fill=base.MUTED, anchor="middle"),
        base.rect(365, 118, 350, 150, fill="#fbf3e3", stroke=WARN, radius=9, stroke_width=1.4),
        base.text(540, 155, "Embedding tolerance", size=13, weight="700", fill=WARN, anchor="middle"),
        base.text(540, 190, f"max |Δ| = {max_diff:.4e}", size=18, weight="700", anchor="middle"),
        base.text(540, 218, f"configured tolerance = {tolerance:.0e}", size=13, anchor="middle"),
        base.text(540, 248, f"the observed maximum is about {tolerance / max_diff:.0f}× below tolerance", size=10.8, fill=base.MUTED, anchor="middle"),
        base.rect(745, 118, 340, 150, fill="#eef0f7", stroke=roles.CONVENTIONAL, radius=9, stroke_width=1.4),
        base.text(915, 155, "Exact comparisons", size=13, weight="700", fill=roles.CONVENTIONAL, anchor="middle"),
        base.text(915, 185, "documents · passages · source text", size=11.5, anchor="middle"),
        base.text(915, 205, "provenance · semantic/BM25 inputs", size=11.5, anchor="middle"),
        base.text(915, 225, "context metadata · exact identifiers", size=11.5, anchor="middle"),
        base.text(915, 250, "no string tolerance; dimensions equal", size=10.8, fill=base.MUTED, anchor="middle"),
        base.text(35, 315, "Query comparison scope", size=13, weight="700"),
        base.text(35, 340, "20-document fixture: 8 frozen queries for S0-S5, S12, S13 and C1. 100-document generated collection: 6 frozen queries for S6-S11.", size=11.2, fill=base.MUTED),
        base.text(35, 362, "Semantic ranking/scores within 1e-6; BM25 and hybrid within 1e-9; exact identifier outcomes must match.", size=11.2, fill=base.MUTED),
        base.text(35, 395, "What the result does and does not mean", size=13, weight="700"),
        base.text(35, 420, "It means the tested incremental result is structurally and numerically equivalent to an independent complete rebuild of the same current source/configuration.", size=11.2, fill=base.MUTED),
        base.text(35, 442, "It does not mean byte-identical embeddings, byte-identical index files, universal correctness or better real-world relevance.", size=11.2, fill=base.MUTED),
        base.text(35, 464, "Index files legitimately differ in generations, timestamps, manifests and build-operation metadata. Embedding values are permitted a small numerical tolerance.", size=11.2, fill=base.MUTED),
    ]
    # Lower panel: measured maximum difference by scenario on a log-ish horizontal scale.
    body.append(base.text(35, 515, "Measured maximum embedding difference by scenario (zero differences shown at the base line)", size=12, weight="700"))
    x0, y0 = 285, 548
    track = 620
    max_scale = 1.2e-7
    for idx, entry in enumerate(data["scenarios"]):
        y = y0 + idx * 13
        value = entry["correctness"]["embedding_max_abs_difference"]
        body.append(base.text(270, y + 3, entry["id"], size=8.4, anchor="end", fill=base.MUTED))
        body.append(base.rect(x0, y - 5, track, 8, fill="#edf3ef", radius=1))
        if value > 0:
            body.append(base.rect(x0, y - 5, max(2.0, value / max_scale * track), 8, fill=WARN, radius=1))
        else:
            body.append(base.text(x0 + 4, y + 3, "0", size=8.0, fill=base.MUTED))
    body.append(base.text(x0 + track + 8, y0 - 3, "max |Δ|", size=9.5, fill=base.MUTED))
    body.append(base.text(x0, y0 + 15 * 13 + 4, "Scenario order: S0, S1, S2, S3, S4, S5, S6, S7, S8, S9, S10, S11, S12, S13, C1.", size=9.2, fill=base.MUTED))
    body.append(base.footer(width, height, "Source: benchmarks/chapter-14-incremental-indexing.json; backend/examples/evaluate_incremental_indexing.rs."))
    roles.write_figure(
        "fig-05-9-correctness-tolerance.svg",
        width,
        height,
        "Retrieval correctness and numerical tolerance summary",
        "Summary of all-scenario correctness, exact structural comparisons and the observed maximum embedding difference against its tolerance.",
        "".join(body),
    )


def main() -> None:
    data = load()
    fig_1()
    fig_2()
    fig_3(data)
    fig_4(data)
    fig_5(data)
    fig_6(data)
    fig_7()
    fig_8(data)
    fig_9(data)
    print("Generated nine Paper 05 SVG figures")


if __name__ == "__main__":
    main()
