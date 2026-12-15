#!/usr/bin/env python3
"""Generate the SVG figures used by the Phase 13A white paper.

Inputs:
  * benchmarks/chapter-13-contextual-enrichment.json
  * benchmarks/chapter-13-raw/private-acceptance.json
  * docs/whitepapers/charts/contextual-boundaries.json

The script uses only the Python standard library. The private input is the
already-sanitized acceptance file; the script never reads a private collection.
"""
from __future__ import annotations

import html
import json
from pathlib import Path
from typing import Sequence

ROOT = Path(__file__).resolve().parents[3]
CHART_DIR = Path(__file__).resolve().parent
BENCHMARK_PATH = ROOT / "benchmarks" / "chapter-13-contextual-enrichment.json"
PRIVATE_PATH = ROOT / "benchmarks" / "chapter-13-raw" / "private-acceptance.json"
BOUNDARY_PATH = CHART_DIR / "contextual-boundaries.json"

SANS = "'Inter','Segoe UI',Roboto,Helvetica,Arial,sans-serif"
INK = "#203028"
MUTED = "#6c7d73"
GRID = "#e2eae5"
PAPER = "#f7faf8"
CARD = "#ffffff"
SEMANTIC = "#2f6f4e"
BM25 = "#bf7a29"
HYBRID = "#4e5f8a"
CONFIG_COLORS = {
    "A": "#8b9a91",
    "B": "#5e8f78",
    "C": "#3d7f60",
    "D": "#c17a2e",
    "E": "#6d5d9a",
    "F": "#1f4d3a",
}


def esc(value: object) -> str:
    return html.escape(str(value), quote=True)


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def text(
    x: float,
    y: float,
    value: object,
    *,
    size: float = 12,
    fill: str = INK,
    anchor: str = "start",
    weight: str = "400",
    family: str = SANS,
    opacity: float = 1.0,
) -> str:
    return (
        f'<text x="{x:.1f}" y="{y:.1f}" font-family="{family}" '
        f'font-size="{size:g}" font-weight="{weight}" fill="{fill}" '
        f'text-anchor="{anchor}" opacity="{opacity:g}">{esc(value)}</text>'
    )


def rect(
    x: float,
    y: float,
    width: float,
    height: float,
    *,
    fill: str,
    stroke: str = "none",
    radius: float = 0,
    opacity: float = 1,
    stroke_width: float = 1,
) -> str:
    return (
        f'<rect x="{x:.1f}" y="{y:.1f}" width="{max(width, 0):.1f}" '
        f'height="{max(height, 0):.1f}" rx="{radius:g}" fill="{fill}" '
        f'stroke="{stroke}" stroke-width="{stroke_width:g}" '
        f'opacity="{opacity:g}"/>'
    )


def line(
    x1: float,
    y1: float,
    x2: float,
    y2: float,
    *,
    stroke: str = GRID,
    width: float = 1,
    opacity: float = 1,
    dash: str | None = None,
) -> str:
    dash_attr = f' stroke-dasharray="{dash}"' if dash else ""
    return (
        f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" '
        f'stroke="{stroke}" stroke-width="{width:g}" opacity="{opacity:g}"'
        f"{dash_attr}/>"
    )


def arrow(x1: float, y1: float, x2: float, y2: float, *, color: str = "#7d8e84", width: float = 1.5) -> str:
    return (
        f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" '
        f'stroke="{color}" stroke-width="{width:g}" marker-end="url(#arrow)"/>'
    )


def svg_document(width: int, height: int, title: str, desc: str, body: str) -> str:
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" role="img" '
        f'aria-labelledby="fig-title fig-desc">\n'
        f'<title id="fig-title">{esc(title)}</title>\n'
        f'<desc id="fig-desc">{esc(desc)}</desc>\n'
        '<defs><marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" '
        'markerWidth="7" markerHeight="7" orient="auto-start-reverse">'
        '<path d="M 0 0 L 10 5 L 0 10 z" fill="#7d8e84"/></marker></defs>\n'
        f'<rect width="{width}" height="{height}" fill="#ffffff"/>\n'
        f"{body}\n"
        "</svg>\n"
    )


def write_svg(filename: str, width: int, height: int, title: str, desc: str, body: str) -> None:
    (CHART_DIR / filename).write_text(
        svg_document(width, height, title, desc, body), encoding="utf-8"
    )


def header(width: int, title: str, subtitle: str, *, right_note: str | None = None) -> str:
    parts = [
        text(36, 38, title, size=22, weight="700"),
        text(36, 61, subtitle, size=12.5, fill=MUTED),
    ]
    if right_note:
        parts.append(text(width - 36, 38, right_note, size=11, fill=MUTED, anchor="end"))
    parts.append(line(36, 76, width - 36, 76, stroke="#cfdbd3", width=1))
    return "".join(parts)


def footer(width: int, height: int, note: str) -> str:
    return text(36, height - 17, note, size=10.5, fill=MUTED, family=SANS)


def legend(x: float, y: float, items: Sequence[tuple[str, str]], *, size: float = 11.5, item_gap: float = 22) -> str:
    parts: list[str] = []
    cursor = x
    for label, color in items:
        parts.append(rect(cursor, y - 10, 11, 11, fill=color, radius=2))
        parts.append(text(cursor + 16, y, label, size=size))
        cursor += 16 + len(label) * size * 0.53 + item_gap
    return "".join(parts)


def y_line(x: float, y: float, width: float, *, color: str = GRID, width_px: float = 1, dash: str | None = None, opacity: float = 1) -> str:
    return line(x, y, x + width, y, stroke=color, width=width_px, dash=dash, opacity=opacity)


def bar_panel(
    x: float,
    y: float,
    width: float,
    height: float,
    title: str,
    groups: Sequence[str],
    series: Sequence[tuple[str, str, Sequence[float]]],
    *,
    y_min: float = 0.0,
    y_max: float = 1.0,
    y_ticks: Sequence[float] | None = None,
    label_values: bool = True,
    value_format: str = "{:.2f}",
    value_size: float = 8.2,
    x_label_size: float = 8.8,
    zero_line: bool = False,
    bar_width_max: float = 20,
    plot_left: float = 38,
    plot_top: float = 37,
    plot_bottom: float = 34,
    plot_right: float = 10,
) -> str:
    parts = [text(x + 2, y + 16, title, size=13.5, weight="700")]
    left = x + plot_left
    top = y + plot_top
    right = x + width - plot_right
    bottom = y + height - plot_bottom
    plot_w = right - left
    plot_h = bottom - top
    if y_ticks is None:
        span = y_max - y_min
        y_ticks = [y_min + span * i / 4 for i in range(5)]

    def y_value(value: float) -> float:
        return bottom - (value - y_min) / (y_max - y_min) * plot_h

    for tick in y_ticks:
        ty = y_value(tick)
        parts.append(y_line(left, ty, plot_w, color=GRID))
        parts.append(text(left - 7, ty + 4, f"{tick:g}", size=9.5, fill=MUTED, anchor="end"))

    n_groups = len(groups)
    group_w = plot_w / n_groups
    n_series = len(series)
    gap = 2.3
    bar_w = min(bar_width_max, (group_w * 0.72 - gap * (n_series - 1)) / n_series)
    total_w = bar_w * n_series + gap * (n_series - 1)
    baseline_y = y_value(0.0) if y_min <= 0 <= y_max else bottom
    if zero_line and y_min <= 0 <= y_max:
        parts.append(y_line(left, baseline_y, plot_w, color="#90a197", width_px=1.2))
    for group_index, group in enumerate(groups):
        center = left + group_w * (group_index + 0.5)
        for series_index, (_name, color, values) in enumerate(series):
            value = values[group_index]
            bar_x = center - total_w / 2 + series_index * (bar_w + gap)
            value_y = y_value(value)
            bar_top = min(value_y, baseline_y)
            bar_height = abs(value_y - baseline_y)
            parts.append(rect(bar_x, bar_top, bar_w, bar_height, fill=color, radius=1.5))
            if label_values:
                label_y = bar_top - 4 if value >= 0 else bar_top + bar_height + 12
                parts.append(
                    text(
                        bar_x + bar_w / 2,
                        label_y,
                        value_format.format(value),
                        size=value_size,
                        fill=MUTED,
                        anchor="middle",
                    )
                )
        parts.append(
            text(
                center,
                bottom + 17,
                group,
                size=x_label_size,
                fill=INK,
                anchor="middle",
            )
        )
    return "".join(parts)


def simple_bar_panel(
    x: float,
    y: float,
    width: float,
    height: float,
    title: str,
    labels: Sequence[str],
    values: Sequence[float],
    colors: Sequence[str],
    *,
    y_max: float,
    y_ticks: Sequence[float] | None = None,
    value_format: str = "{:.0f}",
    value_size: float = 9,
    x_label_size: float = 8.5,
) -> str:
    if y_ticks is None:
        y_ticks = [y_max * i / 4 for i in range(5)]
    parts = [text(x + 2, y + 16, title, size=13.5, weight="700")]
    left = x + 38
    top = y + 37
    right = x + width - 10
    bottom = y + height - 34
    plot_w = right - left
    plot_h = bottom - top

    def y_value(value: float) -> float:
        return bottom - value / y_max * plot_h

    for tick in y_ticks:
        ty = y_value(tick)
        parts.append(y_line(left, ty, plot_w, color=GRID))
        parts.append(text(left - 7, ty + 4, f"{tick:,.0f}" if abs(tick) >= 1000 else f"{tick:g}", size=9.5, fill=MUTED, anchor="end"))

    group_w = plot_w / len(labels)
    bar_w = min(34, group_w * 0.52)
    for index, (label, value, color) in enumerate(zip(labels, values, colors)):
        center = left + group_w * (index + 0.5)
        bar_x = center - bar_w / 2
        bar_top = y_value(value)
        parts.append(rect(bar_x, bar_top, bar_w, bottom - bar_top, fill=color, radius=1.8))
        parts.append(
            text(
                center,
                bar_top - 5,
                value_format.format(value),
                size=value_size,
                fill=MUTED,
                anchor="middle",
            )
        )
        parts.append(
            text(center, bottom + 17, label, size=x_label_size, fill=INK, anchor="middle")
        )
    return "".join(parts)


def panel_box(
    x: float,
    y: float,
    width: float,
    height: float,
    title: str,
    lines: Sequence[str],
    *,
    fill: str = PAPER,
    stroke: str = "#cfdbd3",
    title_color: str = INK,
) -> str:
    parts = [rect(x, y, width, height, fill=fill, stroke=stroke, radius=7, stroke_width=1.2)]
    parts.append(text(x + 12, y + 22, title, size=12.5, weight="700", fill=title_color))
    for index, value in enumerate(lines):
        parts.append(text(x + 12, y + 40 + index * 14, value, size=9.6, fill=MUTED))
    return "".join(parts)


def load_report():
    report = load_json(BENCHMARK_PATH)
    primary = {
        (e["collection_id"], e["experiment_id"]): e
        for e in report["primary_experiments"]
    }
    secondary = {e["experiment_id"]: e for e in report["secondary_experiments"]}
    return report, primary, secondary


def build_figure_1() -> None:
    data = load_json(BOUNDARY_PATH)
    width, height = 1000, 820
    body = [
        header(
            width,
            "Tail balancing moves only the final boundary inside a section",
            "Public supplemental collection; A = baseline, B = tail balancing (minimum 32 tokens, 128-token base).",
            right_note="Figure 04-1",
        ),
        legend(40, 104, [("A: original spans", "#d9a441"), ("B: rebalanced spans", "#3d7f60"), ("short tail", "#a85d17")]),
    ]
    scale = 4.0
    left = 150
    label_x = 92
    y = 140
    for section in data["sections"][:3]:
        body.append(text(left, y, section["heading"], size=15, weight="700"))
        body.append(text(left + 330, y, f"pair total {section['section_total_tokens']} tokens", size=10.5, fill=MUTED))
        for offset, config_id, first_color, second_color, text_color in [
            (0, "A", "#e8c17d", "#c17a2e", "#203028"),
            (46, "B", "#91bfa7", "#3d7f60", "#ffffff"),
        ]:
            row_y = y + 18 + offset
            body.append(text(label_x, row_y + 18, config_id, size=13, weight="700", fill=CONFIG_COLORS[config_id]))
            cursor = left
            spans = section[config_id]
            for index, span in enumerate(spans):
                fill = first_color if index == 0 else second_color
                segment_width = span["tokens"] * scale
                body.append(rect(cursor, row_y, segment_width, 28, fill=fill, stroke="#ffffff", stroke_width=1, radius=2))
                if segment_width >= 42:
                    body.append(text(cursor + segment_width / 2, row_y + 18, str(span["tokens"]), size=11, weight="700", fill=text_color, anchor="middle"))
                else:
                    body.append(text(cursor + segment_width / 2, row_y - 4, str(span["tokens"]), size=10, weight="700", fill=CONFIG_COLORS["A"], anchor="middle"))
                body.append(text(cursor + 2, row_y + 42, f"lines {span['line_start']}–{span['line_end']}", size=9.2, fill=MUTED))
                cursor += segment_width
            body.append(text(cursor + 10, row_y + 18, f"{sum(s['tokens'] for s in spans)} tokens", size=10, fill=MUTED))
            if section[config_id][0]["tail_balanced"]:
                body.append(text(cursor + 10, row_y + 34, "both spans marked tail_balanced", size=9, fill=CONFIG_COLORS["B"]))
        body.append(line(40, y + 80, width - 40, y + 80, stroke=GRID, width=1))
        y += 122

    body.append(text(40, y + 4, "Naturally short sections: one span, no pair to balance", size=14, weight="700"))
    y += 24
    for section in data["sections"][3:]:
        body.append(text(left, y + 15, f"{section['heading']}  ·  {section['section_total_tokens']} tokens  ·  lines {section['A'][0]['line_start']}–{section['A'][0]['line_end']}", size=10.5))
        body.append(rect(left, y + 22, section["section_total_tokens"] * scale, 22, fill="#c9d9ce", stroke="#91bfa7", stroke_width=1, radius=2))
        body.append(text(left + 6, y + 37, "unchanged in B", size=9.5, fill=INK))
        y += 52
    body.append(text(40, height - 48, "B also includes the inter-piece blank separator that the base chunker left outside both spans. The source text is not edited.", size=10.5, fill=MUTED))
    body.append(footer(width, height, "Source: docs/whitepapers/charts/contextual-boundaries.json; values verified with chunk_document_with_passage_config."))
    write_svg(
        "fig-04-1-tail-boundaries.svg",
        width,
        height,
        "Tail balancing moves only the final boundary inside a section",
        "Timeline diagram of A and B passage boundaries for Real restore, Pump A Installation and the inspection hold register, plus unchanged naturally short sections.",
        "".join(body),
    )


def build_figure_2() -> None:
    width, height = 1000, 820
    body = [
        header(
            width,
            "Original passages remain the source; semantic and lexical inputs are independent",
            "The retrieval representation can differ per channel while provenance and the original passage remain first-class.",
            right_note="Figure 04-2",
        ),
    ]
    top_y = 104
    body.append(panel_box(40, top_y, 235, 62, "Source Markdown / text", ["read-only document tree"]))
    body.append(arrow(282, top_y + 31, 320, top_y + 31))
    body.append(panel_box(327, top_y, 270, 62, "Directory loader", ["source fingerprint; stable IDs, titles, heading paths"]))
    body.append(arrow(604, top_y + 31, 642, top_y + 31))
    body.append(panel_box(649, top_y, 310, 62, "Heading-aware chunker 128/0", ["Optional pair-local tail balancing"]))
    body.append(arrow(490, top_y + 62, 490, 196))
    body.append(panel_box(110, 200, 780, 92, "Original passage: source text, title, heading path, section heading, line range", [
        "Passage.text is never rewritten to include context. Source order and provenance stay with the passage.",
        "The exact identifier map reads document ID, title and this original passage text only.",
    ], fill="#f1f7f2"))
    body.append(arrow(205, 292, 205, 335))
    body.append(arrow(795, 292, 795, 335))
    body.append(panel_box(80, 340, 380, 92, "Semantic retrieval input", [
        "optional semantic prefix + original passage",
        "semantic policy and 48-token budget are independent",
    ], fill="#edf6f0"))
    body.append(panel_box(540, 340, 380, 92, "BM25 retrieval input", [
        "optional BM25 prefix + original passage",
        "BM25 policy and 48-token budget are independent",
    ], fill="#fbf3e7"))
    body.append(arrow(270, 432, 270, 474))
    body.append(arrow(730, 432, 730, 474))
    body.append(panel_box(80, 480, 380, 62, "Semantic index", ["Candle MiniLM embeddings; 384 dimensions"], fill="#f1f7f2"))
    body.append(panel_box(540, 480, 380, 62, "BM25 index", ["postings, lengths and document frequencies"], fill="#fbf3e7"))
    body.append(arrow(270, 542, 430, 582))
    body.append(arrow(730, 542, 570, 582))
    body.append(panel_box(230, 586, 540, 64, "Hybrid ranking", ["RRF with k = 60; exact identifier constraint; source-only identifier map"], fill="#f1f2f8"))
    body.append(arrow(500, 650, 500, 684))
    body.append(panel_box(230, 689, 540, 70, "API and frontend", [
        "original passage text + labelled source headings",
        "expandable semantic/BM25 inputs; tail badge; schema-2 cache",
    ], fill="#f7faf8"))
    body.append(text(40, 790, "Both channels store the same original passage; retrieval inputs are separate metadata and are shown as such.", size=10.5, fill=MUTED))
    body.append(footer(width, height, "Source: docs/13-contextual-passage-enrichment.md; backend/src/context.rs, search.rs, bm25.rs and hybrid.rs."))
    write_svg(
        "fig-04-2-enrichment-architecture.svg",
        width,
        height,
        "Contextual enrichment architecture",
        "Architecture diagram showing source document, heading-aware chunking, optional tail balancing, original passage provenance, independent semantic and BM25 inputs, indexes, hybrid ranking and API/frontend presentation.",
        "".join(body),
    )


def build_figure_3(report, primary) -> None:
    width, height = 980, 560
    methods = [("Semantic", SEMANTIC), ("BM25", BM25), ("Hybrid", HYBRID)]
    groups = list("ABCDEF")
    series = []
    for name, color in methods:
        values = [primary[("contextual", cfg)]["metrics"]["overall"][name.lower()]["passage"]["mrr_at_10"] for cfg in groups]
        series.append((name, color, values))
    body = [
        header(
            width,
            "Passage MRR on the supplemental collection",
            "Higher is better. Passage Recall and MRR use the 29 answerable labeled section queries.",
            right_note="Figure 04-3",
        ),
        legend(40, 106, methods),
        bar_panel(30, 118, 920, 360, "Passage MRR@10", groups, series, y_min=0.0, y_max=1.0, y_ticks=[0.0, 0.25, 0.5, 0.75, 1.0], value_format="{:.2f}", value_size=7.5, x_label_size=10),
        text(40, 510, "C and E have the strongest semantic passage MRR; F has the strongest hybrid passage MRR. Tail balancing alone (B) does not improve all methods.", size=10.5, fill=MUTED),
    ]
    body.append(footer(width, height, "Source: benchmarks/chapter-13-contextual-enrichment.json; primary experiments, supplemental collection."))
    write_svg(
        "fig-04-3-retrieval-quality.svg",
        width,
        height,
        "Passage MRR by configuration on the supplemental collection",
        "Grouped bar chart of semantic, BM25 and hybrid passage MRR@10 for configurations A through F.",
        "".join(body),
    )


def build_figure_4(report, primary) -> None:
    width, height = 980, 560
    methods = [("Semantic", SEMANTIC), ("BM25", BM25), ("Hybrid", HYBRID)]
    groups = list("ABCDEF")
    series = []
    for name, color in methods:
        values = []
        for cfg in groups:
            queries = [q for q in primary[("contextual", cfg)]["queries"] if q["procedural"] is not None]
            values.append(sum(1 for q in queries if q[name.lower()]["procedural"]["complete_top5"]) / len(queries))
        series.append((name, color, values))
    body = [
        header(
            width,
            "Procedural completeness in the top five",
            "Higher is better. Fifteen supplemental queries have authored procedural source spans.",
            right_note="Figure 04-4",
        ),
        legend(40, 106, methods),
        bar_panel(30, 118, 920, 360, "Top-5 procedural completeness", groups, series, y_min=0.0, y_max=1.0, y_ticks=[0.0, 0.25, 0.5, 0.75, 1.0], value_format="{:.2f}", value_size=7.5, x_label_size=10),
        text(40, 510, "Tail balancing alone (B) already raises the hybrid top-5 rate to 1.000. F combines that with context and improves semantic and BM25 completeness.", size=10.5, fill=MUTED),
    ]
    body.append(footer(width, height, "Source: benchmarks/chapter-13-contextual-enrichment.json; 15 procedurally annotated queries."))
    write_svg(
        "fig-04-4-procedural-completeness.svg",
        width,
        height,
        "Procedural completeness by configuration",
        "Grouped bar chart of semantic, BM25 and hybrid top-five procedural completeness for configurations A through F.",
        "".join(body),
    )


def build_figure_5(report, primary) -> None:
    width, height = 980, 600
    groups = list("ABCDEF")
    colors = [CONFIG_COLORS[cfg] for cfg in groups]
    tokens = [primary[("contextual", cfg)]["passage_statistics"]["total_embedding_input_tokens"] for cfg in groups]
    persisted = [primary[("contextual", cfg)]["costs"]["persisted_index_bytes"] for cfg in groups]
    body = [
        header(
            width,
            "Context overhead: input tokens and persisted bytes",
            "Supplemental collection; passage count and embedding dimensions are unchanged.",
            right_note="Figure 04-5",
        ),
        simple_bar_panel(36, 100, 450, 390, "Embedding input tokens", groups, tokens, colors, y_max=6000, y_ticks=[0, 1500, 3000, 4500, 6000], value_format="{:,.0f}"),
        simple_bar_panel(500, 100, 450, 390, "Persisted cache bytes", groups, persisted, colors, y_max=400000, y_ticks=[0, 100000, 200000, 300000, 400000], value_format="{:,.0f}"),
        text(40, 520, "F adds 18.6% embedding input tokens and 34.6% persisted bytes over A on this collection. On Phase 11 the same comparisons are 9.9% and 33.7%.", size=10.5, fill=MUTED),
        text(40, 540, "The extra bytes are context strings, diagnostics and BM25 terms; embedding bytes are unchanged. See the storage component table in the paper.", size=10.5, fill=MUTED),
    ]
    body.append(footer(width, height, "Source: benchmarks/chapter-13-contextual-enrichment.json; supplemental collection."))
    write_svg(
        "fig-04-5-context-overhead.svg",
        width,
        height,
        "Context token and storage overhead",
        "Bar charts of supplemental embedding input tokens and persisted cache bytes for configurations A through F.",
        "".join(body),
    )


def build_figure_6(report, primary) -> None:
    width, height = 980, 620
    groups = list("ABCDEF")
    duplicates = [primary[("contextual", cfg)]["metrics"]["overall"]["hybrid"]["duplicate_documents_top5"]["mean_per_query"] for cfg in groups]
    body = [
        header(
            width,
            "Context increases duplicate documents and exposes context-only identifiers",
            "Exact hybrid identifier accuracy remains 1.000; context-only matches are reported separately.",
            right_note="Figure 04-6",
        ),
    ]
    body.append(
        bar_panel(
            30,
            110,
            440,
            430,
            "Hybrid duplicate-document mean per query",
            groups,
            [("Hybrid", HYBRID, duplicates)],
            y_min=0.0,
            y_max=3.0,
            y_ticks=[0.0, 0.75, 1.5, 2.25, 3.0],
            value_format="{:.3f}",
            value_size=9,
            x_label_size=10,
        )
    )
    context_groups = ["C", "D", "E", "F"]
    sem = [primary[("contextual", cfg)]["context_identifier"]["semantic"]["context_only_results"] for cfg in context_groups]
    bm = [primary[("contextual", cfg)]["context_identifier"]["bm25"]["context_only_results"] for cfg in context_groups]
    body.append(
        bar_panel(
            500,
            110,
            450,
            430,
            "Context-only identifier results",
            context_groups,
            [("Semantic", SEMANTIC, sem), ("BM25", BM25, bm)],
            y_min=0.0,
            y_max=6.0,
            y_ticks=[0.0, 1.5, 3.0, 4.5, 6.0],
            value_format="{:.0f}",
            value_size=9,
            x_label_size=10,
        )
    )
    body.append(legend(780, 108, [("Semantic", SEMANTIC), ("BM25", BM25)], size=10.5))
    body.append(text(40, 552, "Supplemental collection: duplicates are measured in the top five over all 33 queries; the identifier audit covers 8 identifier-bearing queries.", size=10.5, fill=MUTED))
    body.append(text(40, 572, "C/D/E/F produce 5 context-only results in each configured channel; exact hybrid produces 0. The first example is head-01:semantic.", size=10.5, fill=MUTED))
    body.append(footer(width, height, "Source: benchmarks/chapter-13-contextual-enrichment.json; context_identifier and identifier audit fields."))
    write_svg(
        "fig-04-6-duplicate-identifier.svg",
        width,
        height,
        "Duplicate documents and context-only identifier diagnostics",
        "Bar charts of hybrid duplicate-document mean and context-only semantic/BM25 identifier results for supplemental configurations.",
        "".join(body),
    )


def rank_value(value):
    return 6 if value is None else value


def build_figure_7() -> None:
    data = load_json(PRIVATE_PATH)
    width, height = 1000, 620
    categories = [
        ("reverse_receipt", "Reverse\nreceipt"),
        ("inspection", "Inspection"),
        ("authentication", "Authentication"),
        ("stock_count", "Stock\ncount"),
        ("backup_restore", "Backup /\nrestore"),
        ("production_readiness", "Production\nreadiness"),
    ]
    by_config = {cfg: {q["category"]: q for q in data["configurations"][cfg]["cold"]["queries"]} for cfg in ("A", "F")}
    body = [
        header(
            width,
            "Sanitized acceptance: direct-source rank in the hybrid top five",
            "Historical Phase 10 direct-source rank; rank 1 is best, rank 6 means not in the top five. Shaded columns are targeted acceptance issues.",
            right_note="Figure 04-7",
        ),
        legend(40, 106, [("A baseline", MUTED), ("F combined", CONFIG_COLORS["F"])]),
    ]
    left, right, top, bottom = 180, 950, 140, 420
    label_y = top - 8
    for rank in range(1, 7):
        y = top + (rank - 1) * (bottom - top) / 5
        body.append(y_line(left, y, right - left, color=GRID if rank < 6 else "#c9d9ce", dash="4 4" if rank == 6 else None))
        label = str(rank) if rank < 6 else "not in top 5"
        body.append(text(left - 10, y + 4, label, size=10, fill=MUTED, anchor="end"))
    # Highlight target categories.
    slot = (right - left) / len(categories)
    for index in (0, 1, 3):
        body.append(rect(left + index * slot + 4, top - 24, slot - 8, bottom - top + 28, fill="#f4f8f5", radius=4, opacity=0.7))
    for index, (key, label) in enumerate(categories):
        center = left + slot * (index + 0.5)
        body.append(text(center, bottom + 30, label, size=10, fill=INK, anchor="middle"))
        for cfg, offset, color in (("A", -0.14, MUTED), ("F", 0.14, CONFIG_COLORS["F"])):
            rank = by_config[cfg][key]["methods"]["hybrid"]["phase10_source_rank"]
            x = center + offset * slot
            y = top + (rank_value(rank) - 1) * (bottom - top) / 5
            if rank is None:
                body.append(text(x, y + 4, "×", size=17, fill=color, anchor="middle", weight="700"))
            else:
                body.append(rect(x - 5, y - 5, 10, 10, fill=color, radius=5))
                body.append(text(x + 10, y + 4, str(rank), size=9, fill=MUTED))
    body.append(text(40, 500, "Reverse receipt: A rank 2 -> F rank 1. Inspection: A not in top five -> F rank 5. Stock count: A and F both rank 2.", size=10.8, fill=INK))
    body.append(text(40, 520, "The historical Phase 11 top source remains hybrid rank 1 for inspection, authentication, stock count, backup/restore and production readiness; reverse moves from 1 to 2.", size=10.2, fill=MUTED))
    body.append(text(40, 540, "This is a six-query, single-session, unlabeled acceptance. It is not an independently reproducible public experiment and has no private text.", size=10.2, fill=MUTED))
    body.append(footer(width, height, "Source: benchmarks/chapter-13-raw/private-acceptance.json; sanitized evidence only."))
    write_svg(
        "fig-04-7-private-acceptance.svg",
        width,
        height,
        "Sanitized real-world acceptance direct-source ranks",
        "Ranked point chart of historical direct-source ranks in the hybrid top five for six acceptance categories, baseline A versus candidate F.",
        "".join(body),
    )


def main() -> None:
    report, primary, _secondary = load_report()
    build_figure_1()
    build_figure_2()
    build_figure_3(report, primary)
    build_figure_4(report, primary)
    build_figure_5(report, primary)
    build_figure_6(report, primary)
    build_figure_7()
    print("Wrote figures 04-1 through 04-7 to", CHART_DIR)


if __name__ == "__main__":
    main()
