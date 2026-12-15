#!/usr/bin/env python3
"""Generate the SVG figures used by the Phase 11A white paper.

Inputs:
  * benchmarks/chapter-11-chunking.json
  * docs/whitepapers/charts/chunks-receiving.json
  * docs/whitepapers/charts/chunks-inspection.json

The script uses only the Python standard library. The chunk JSON files are
produced by backend/examples/chunking_whitepaper.rs using the actual chunker.
"""
from __future__ import annotations

import html
import json
import re
from pathlib import Path
from typing import Sequence


ROOT = Path(__file__).resolve().parents[3]
CHART_DIR = Path(__file__).resolve().parent
BENCHMARK_PATH = ROOT / "benchmarks" / "chapter-11-chunking.json"

SANS = "'Inter','Segoe UI',Roboto,Helvetica,Arial,sans-serif"
MONO = "'SFMono-Regular',Consolas,'Liberation Mono',monospace"

INK = "#203028"
MUTED = "#6c7d73"
GRID = "#e2eae5"
PAPER = "#f7faf8"
CARD = "#ffffff"
FIXED = "#c17a2e"
FIXED_LIGHT = "#e3b273"
HEADING = "#3d7f60"
HEADING_LIGHT = "#91bfa7"
SEMANTIC = "#2f6f4e"
BM25 = "#bf7a29"
HYBRID = "#4e5f8a"

CONFIG_ORDER = [
    "fixed-128-0",
    "fixed-128-16",
    "heading-128-0",
    "heading-128-16",
    "heading-254-32",
]
SHORT_LABEL = {
    "fixed-128-0": "F 128/0",
    "fixed-128-16": "F 128/16",
    "heading-128-0": "H 128/0",
    "heading-128-16": "H 128/16",
    "heading-254-32": "H 254/32",
}
LONG_LABEL = {
    "fixed-128-0": "Fixed 128/0",
    "fixed-128-16": "Fixed 128/16",
    "heading-128-0": "Heading 128/0",
    "heading-128-16": "Heading 128/16",
    "heading-254-32": "Heading 254/32",
}
CONFIG_COLOR = {
    "fixed-128-0": "#d9a441",
    "fixed-128-16": "#b96a27",
    "heading-128-0": "#78ad8f",
    "heading-128-16": "#3d7f60",
    "heading-254-32": "#1f4d3a",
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


def svg_document(width: int, height: int, title: str, desc: str, body: str) -> str:
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" role="img" '
        f'aria-labelledby="fig-title fig-desc">\n'
        f"<title id=\"fig-title\">{esc(title)}</title>\n"
        f"<desc id=\"fig-desc\">{esc(desc)}</desc>\n"
        f'<rect width="{width}" height="{height}" fill="#ffffff"/>\n'
        f"{body}\n"
        "</svg>\n"
    )


def write_svg(filename: str, width: int, height: int, title: str, desc: str, body: str) -> None:
    (CHART_DIR / filename).write_text(
        svg_document(width, height, title, desc, body), encoding="utf-8"
    )


def header(
    width: int,
    title: str,
    subtitle: str,
    *,
    right_note: str | None = None,
) -> str:
    parts = [
        text(36, 38, title, size=22, weight="700"),
        text(36, 61, subtitle, size=12.5, fill=MUTED),
    ]
    if right_note:
        parts.append(text(width - 36, 38, right_note, size=11, fill=MUTED, anchor="end"))
    parts.append(line(36, 76, width - 36, 76, stroke="#cfdbd3", width=1))
    return "".join(parts)


def footer(width: int, height: int, note: str) -> str:
    return text(
        36,
        height - 17,
        note,
        size=10.5,
        fill=MUTED,
        family=SANS,
    )


def legend(
    x: float,
    y: float,
    items: Sequence[tuple[str, str]],
    *,
    size: float = 11.5,
    item_gap: float = 22,
) -> str:
    parts: list[str] = []
    cursor = x
    for label, color in items:
        parts.append(rect(cursor, y - 10, 11, 11, fill=color, radius=2))
        parts.append(text(cursor + 16, y, label, size=size))
        cursor += 16 + len(label) * size * 0.53 + item_gap
    return "".join(parts)


def y_line(
    x: float,
    y: float,
    width: float,
    *,
    color: str = GRID,
    width_px: float = 1,
    dash: str | None = None,
    opacity: float = 1,
) -> str:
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
                if value >= 0:
                    label_y = bar_top - 4
                else:
                    label_y = bar_top + bar_height + 12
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
        parts.append(text(left - 7, ty + 4, f"{tick:g}", size=9.5, fill=MUTED, anchor="end"))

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


def load_benchmark() -> tuple[dict, dict[str, dict]]:
    report = load_json(BENCHMARK_PATH)
    configs = {
        configuration["configuration"]["id"]: configuration
        for configuration in report["configurations"]
    }
    return report, configs


def config_metric(configs: dict[str, dict], config_id: str, method: str, scope: str, metric: str) -> float:
    return configs[config_id]["metrics"]["overall"][method][scope][metric]


def config_identifier_metric(configs: dict[str, dict], config_id: str, metric: str):
    return configs[config_id]["metrics"]["overall"]["hybrid"]["identifier"][metric]


def parse_headings(path: Path) -> list[dict]:
    headings = []
    fence = False
    for line_number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        stripped = line.strip()
        if stripped.startswith("```"):
            fence = not fence
            continue
        if fence:
            continue
        match = re.match(r"^(#{1,6})\s+(.*?)\s*#*\s*$", line)
        if match:
            headings.append(
                {
                    "level": len(match.group(1)),
                    "title": match.group(2).strip(),
                    "line": line_number,
                }
            )
    return headings


def line_start_bytes(text: str) -> list[int]:
    starts = []
    offset = 0
    for line in text.splitlines(keepends=True):
        starts.append(offset)
        offset += len(line.encode("utf-8"))
    starts.append(offset)
    return starts


def heading_tree(headings: Sequence[dict]) -> list[dict]:
    roots: list[dict] = []
    stack: list[dict] = []
    for heading in headings:
        node = {**heading, "children": []}
        while stack and stack[-1]["level"] >= node["level"]:
            stack.pop()
        if stack:
            stack[-1]["children"].append(node)
        else:
            roots.append(node)
        stack.append(node)
    return roots


def build_figure_1() -> None:
    data = load_json(CHART_DIR / "chunks-receiving.json")
    source = ROOT / data["source"]
    headings = parse_headings(source)
    h1 = next((heading for heading in headings if heading["level"] == 1), None)
    h2 = [heading for heading in headings if heading["level"] == 2]
    source_lines = data["source_lines"]
    by_id = {config["id"]: config for config in data["configurations"]}
    width, height = 1450, 700
    plot_left, plot_right = 220, 1400
    plot_w = plot_right - plot_left
    row_top, row_h, bar_h = 170, 82, 25
    plot_bottom = row_top + row_h * len(CONFIG_ORDER)

    def x_unit(unit: float) -> float:
        return plot_left + unit / source_lines * plot_w

    body = [
        header(
            width,
            "Chunk boundaries on identical source content",
            "Actual output for the public fictional 'Receiving and Receipt Reversal' procedure (83 source lines).",
        )
    ]
    body.append(
        legend(
            36,
            100,
            [("Fixed-token chunks", FIXED), ("Heading-aware chunks", HEADING)],
        )
    )
    body.append(
        text(
            640,
            100,
            "Translucent bars overlap where passage text is repeated.",
            size=11,
            fill=MUTED,
        )
    )

    # Light section bands make heading-boundary alignments visible.
    section_starts = [1] + [heading["line"] for heading in h2]
    for index, start_line in enumerate(section_starts):
        end_line = section_starts[index + 1] if index + 1 < len(section_starts) else source_lines + 1
        fill = "#f4f8f5" if index % 2 else "#f8fbf9"
        if index == 0:
            fill = "#eef4f0"
        body.append(
            rect(
                x_unit(start_line - 1),
                158,
                x_unit(end_line - 1) - x_unit(start_line - 1),
                plot_bottom - 158,
                fill=fill,
            )
        )

    if h1:
        body.append(
            text(
                plot_left,
                126,
                f"H1  {h1['title']}  (document title, L{h1['line']})",
                size=11.5,
                weight="600",
                fill="#315541",
            )
        )
    for heading in h2:
        x = x_unit(heading["line"] - 1)
        body.append(
            text(
                x + 4,
                151,
                f"H2  {heading['title']}",
                size=10.5,
                weight="600",
                fill="#3d6b52",
            )
        )
        body.append(
            line(
                x,
                158,
                x,
                plot_bottom,
                stroke="#aebfb5",
                width=1,
                dash="3 4",
                opacity=0.9,
            )
        )

    for row_index, config_id in enumerate(CONFIG_ORDER):
        config = by_id[config_id]
        chunks = config["chunks"]
        row_y = row_top + row_index * row_h
        bar_y = row_y + (row_h - bar_h) / 2
        color = FIXED if config["strategy"] == "fixed" else HEADING
        stroke = "#8b5723" if config["strategy"] == "fixed" else "#285940"
        body.append(
            text(36, row_y + 36, LONG_LABEL[config_id], size=12.2, weight="700")
        )
        body.append(
            text(
                36,
                row_y + 53,
                f"{len(chunks)} chunks",
                size=9.8,
                fill=MUTED,
            )
        )
        for chunk in chunks:
            x1 = x_unit(chunk["line_start"] - 1)
            x2 = x_unit(chunk["line_end"])
            bar_width = x2 - x1
            body.append(
                rect(
                    x1,
                    bar_y,
                    bar_width,
                    bar_h,
                    fill=color,
                    stroke=stroke,
                    radius=2,
                    opacity=0.32,
                    stroke_width=0.9,
                )
            )
            if bar_width > 35:
                body.append(
                    text(
                        (x1 + x2) / 2,
                        bar_y + 16,
                        f"{chunk['index']} · {chunk['token_count']}t",
                        size=8.5,
                        fill="#1f3329",
                        anchor="middle",
                    )
                )

    body.append(
        text(
            plot_right,
            row_top + 18,
            "22-token tail (L82–83)",
            size=9.6,
            fill="#7d4d1e",
            anchor="end",
        )
    )

    axis_y = plot_bottom + 10
    body.append(line(plot_left, axis_y, plot_right, axis_y, stroke="#687a70", width=1.2))
    for tick in [1, 10, 20, 30, 40, 50, 60, 70, 80]:
        x = x_unit(tick - 1)
        body.append(line(x, axis_y, x, axis_y + 5, stroke="#687a70", width=1))
        body.append(text(x, axis_y + 19, str(tick), size=9.6, fill=MUTED, anchor="middle"))
    body.append(
        text(
            plot_left,
            axis_y + 39,
            "source line (1-based)",
            size=10.5,
            fill=MUTED,
        )
    )
    body.append(
        footer(
            width,
            height,
            "Source: actual chunk_document output for datasets/chunking/docs/operations/receiving.md. Bars are 1-based line extents; labels are passage index and content tokens.",
        )
    )
    write_svg(
        "fig-1-chunk-timelines.svg",
        width,
        height,
        "Chunk boundaries on identical source content",
        "A five-row timeline comparing fixed-token and heading-aware chunk boundaries on the fictional Receiving and Receipt Reversal procedure.",
        "".join(body),
    )


def build_figure_2() -> None:
    data = load_json(CHART_DIR / "chunks-inspection.json")
    source = ROOT / data["source"]
    source_text = source.read_text(encoding="utf-8")
    headings = parse_headings(source)
    roots = heading_tree(headings)
    heading_config = next(
        config for config in data["configurations"] if config["id"] == "heading-128-0"
    )
    chunk = next(
        chunk
        for chunk in heading_config["chunks"]
        if chunk["section_heading"] == "Disposition options"
    )
    width, height = 1340, 700
    body = [
        header(
            width,
            "Heading hierarchy and passage provenance",
            "The heading-aware chunker keeps document structure and source location with each passage.",
        )
    ]
    body.append(rect(36, 104, 580, 540, fill="#f8fbf9", stroke="#d6e2da", radius=12))
    body.append(rect(650, 104, 664, 540, fill="#f8fbf9", stroke="#d6e2da", radius=12))
    body.append(text(56, 136, "Heading hierarchy", size=13.5, weight="700"))

    depth_colors = {1: "#1f4d3a", 2: "#3d7f60", 3: "#6fa98a"}

    def render_nodes(nodes: Sequence[dict], depth: int, y_start: float) -> float:
        y = y_start
        for node in nodes:
            badge_x = 56 + depth * 28
            body.append(
                rect(
                    badge_x,
                    y - 15,
                    30,
                    18,
                    fill=depth_colors.get(node["level"], HEADING),
                    radius=4,
                )
            )
            body.append(
                text(
                    badge_x + 15,
                    y - 1,
                    f"H{node['level']}",
                    size=9.5,
                    fill="#ffffff",
                    anchor="middle",
                    weight="700",
                )
            )
            body.append(
                text(badge_x + 39, y, node["title"], size=12, weight="500")
            )
            body.append(
                text(
                    596,
                    y,
                    f"L{node['line']}",
                    size=10,
                    fill=MUTED,
                    anchor="end",
                )
            )
            y += 34
            if node["children"]:
                y = render_nodes(node["children"], depth + 1, y)
        return y

    render_nodes(roots, 0, 180)
    body.append(
        text(
            56,
            500,
            "The H1-only title section is not emitted as a standalone",
            size=10.5,
            fill=MUTED,
        )
    )
    body.append(
        text(
            56,
            516,
            "passage. Its title remains in every descendant heading path.",
            size=10.5,
            fill=MUTED,
        )
    )

    body.append(text(678, 140, "Passage provenance in the heading-aware index", size=15, weight="700"))
    body.append(
        text(
            678,
            160,
            "Metadata travels with each passage; it is not reconstructed at query time.",
            size=10.5,
            fill=MUTED,
        )
    )
    fields = [
        ("SOURCE PATH", data["source"], True, 195),
        ("DOCUMENT TITLE", "Inspection Failures and CAPA", False, 227),
        ("SECTION HEADING", chunk["section_heading"], False, 259),
    ]
    for label, value, mono, y in fields:
        body.append(text(678, y, label, size=9.5, fill=MUTED, weight="600"))
        body.append(
            text(
                860,
                y,
                value,
                size=10.5 if mono else 12,
                family=MONO if mono else SANS,
            )
        )

    body.append(text(678, 291, "HEADING HIERARCHY", size=9.5, fill=MUTED, weight="600"))
    for line_index, part in enumerate(chunk["heading_path"]):
        prefix = "" if line_index == 0 else "› "
        body.append(
            text(
                860,
                291 + line_index * 16,
                f"{prefix}{part}",
                size=11.2,
                fill=INK,
            )
        )
    body.append(text(678, 357, "SOURCE LINE RANGE", size=9.5, fill=MUTED, weight="600"))
    body.append(
        text(
            860,
            357,
            f"L{chunk['line_start']}–L{chunk['line_end']} (1-based, inclusive)",
            size=12,
        )
    )
    body.append(text(678, 389, "CONTENT TOKENS", size=9.5, fill=MUTED, weight="600"))
    body.append(text(860, 389, str(chunk["token_count"]), size=12))
    body.append(text(678, 421, "CHUNKING STRATEGY", size=9.5, fill=MUTED, weight="600"))
    body.append(text(860, 421, heading_config["strategy"], size=12))

    body.append(text(678, 456, "PASSAGE TEXT (FIRST LINES)", size=9.5, fill=MUTED, weight="600"))
    body.append(rect(678, 466, 608, 142, fill="#ffffff", stroke="#d6e2da", radius=7))
    source_lines = source_text.splitlines()
    for line_index in range(5):
        line_number = chunk["line_start"] + line_index
        if line_number > len(source_lines):
            break
        value = source_lines[line_number - 1]
        if len(value) > 88:
            value = value[:85] + "…"
        y = 487 + line_index * 18
        body.append(
            text(
                692,
                y,
                f"{line_number:>2}",
                size=9.2,
                fill=MUTED,
                family=MONO,
            )
        )
        body.append(text(732, y, value, size=9.2, family=MONO))
    body.append(
        footer(
            width,
            height,
            "Source: headings parsed from datasets/chunking/docs/quality/inspection-failures.md; passage metadata and excerpt from the actual heading-128-0 chunk output.",
        )
    )
    write_svg(
        "fig-2-heading-hierarchy-provenance.svg",
        width,
        height,
        "Heading hierarchy and passage provenance",
        "The heading hierarchy of the inspection-failure procedure and a metadata card for an actual heading-128-0 passage.",
        "".join(body),
    )


def build_figure_3() -> None:
    data = load_json(CHART_DIR / "chunks-inspection.json")
    source = ROOT / data["source"]
    source_text = source.read_text(encoding="utf-8")
    line_starts = line_start_bytes(source_text)
    by_id = {config["id"]: config for config in data["configurations"]}
    fixed0 = by_id["fixed-128-0"]
    fixed16 = by_id["fixed-128-16"]
    cascade = fixed16["chunks"][1:13]
    tiny_chunks = [chunk for chunk in fixed16["chunks"] if chunk["token_count"] < 32]
    tiny = len(tiny_chunks)
    tiny_min = min(chunk["token_count"] for chunk in tiny_chunks)
    tiny_max = max(chunk["token_count"] for chunk in tiny_chunks)
    width, height = 1250, 660
    plot_left, plot_right = 210, 1180
    x_min = min(chunk["start_byte"] for chunk in cascade) - 10
    x_max = max(chunk["end_byte"] for chunk in cascade) + 10
    plot_w = plot_right - plot_left

    def x_byte(byte_offset: float) -> float:
        return plot_left + (byte_offset - x_min) / (x_max - x_min) * plot_w

    body = [
        header(
            width,
            "The overlap cascade in fixed-token 128/16",
            "Twelve consecutive windows on the public inspection-failure procedure share one end boundary.",
        )
    ]
    cards = [
        (36, 360, str(len(fixed16["chunks"])), "passages in this document"),
        (412, 360, str(tiny), f"passages of {tiny_min}–{tiny_max} tokens"),
        (788, 400, f"{len(fixed0['chunks'])}", "passages under fixed 128/0"),
    ]
    for x, card_width, value, label in cards:
        body.append(rect(x, 90, card_width, 52, fill="#f8fbf9", stroke="#d6e2da", radius=8))
        body.append(text(x + 16, 121, value, size=21, weight="700", fill="#7d4d1e"))
        body.append(text(x + 64, 120, label, size=10.5, fill=MUTED))

    row_top = 190
    row_h = 28
    bar_h = 16
    bottom = row_top + row_h * len(cascade)
    body.append(
        rect(
            x_byte(cascade[1]["start_byte"]),
            166,
            x_byte(cascade[-1]["end_byte"]) - x_byte(cascade[1]["start_byte"]),
            bottom - 166,
            fill="#f8efe4",
        )
    )
    line_markers = [16, 17, 18, 20, 22]
    for line_number in line_markers:
        x = x_byte(line_starts[line_number - 1])
        body.append(
            line(
                x,
                166,
                x,
                bottom,
                stroke="#b9c8be",
                width=0.9,
                dash="3 4",
                opacity=0.9,
            )
        )
        body.append(
            text(
                x,
                158,
                f"L{line_number}",
                size=9.5,
                fill=MUTED,
                anchor="middle",
            )
        )
    end_x = x_byte(cascade[-1]["end_byte"])
    body.append(
        line(end_x, 166, end_x, bottom, stroke="#7d4d1e", width=1.3, dash="5 4")
    )
    body.append(
        text(
            end_x - 4,
            182,
            "shared end",
            size=9.5,
            fill="#7d4d1e",
            anchor="end",
        )
    )

    for row_index, chunk in enumerate(cascade):
        y = row_top + row_index * row_h
        bar_y = y + (row_h - bar_h) / 2
        x1 = x_byte(chunk["start_byte"])
        x2 = x_byte(chunk["end_byte"])
        body.append(
            text(
                36,
                y + 17,
                f"C{chunk['index']} · {chunk['token_count']} tokens",
                size=10.2,
                fill=INK,
                weight="600" if chunk["token_count"] < 32 else "400",
            )
        )
        body.append(
            rect(
                x1,
                bar_y,
                x2 - x1,
                bar_h,
                fill="#b96a27" if chunk["token_count"] < 32 else "#d9a441",
                stroke="#8b5723",
                radius=1.5,
                opacity=0.82,
                stroke_width=0.7,
            )
        )

    axis_y = bottom + 10
    body.append(line(plot_left, axis_y, plot_right, axis_y, stroke="#687a70", width=1.2))
    for tick in range(600, 841, 50):
        x = x_byte(tick)
        body.append(line(x, axis_y, x, axis_y + 5, stroke="#687a70", width=1))
        body.append(text(x, axis_y + 19, str(tick), size=9.4, fill=MUTED, anchor="middle"))
    body.append(
        text(
            plot_left,
            axis_y + 39,
            "byte offset within the example file",
            size=10.5,
            fill=MUTED,
        )
    )
    body.append(
        text(
            plot_left,
            axis_y + 58,
            "Each row is one passage window. C1 is 50 tokens; C2–C12 are the 11 short windows.",
            size=10.5,
            fill=MUTED,
        )
    )
    body.append(
        footer(
            width,
            height,
            "Source: actual chunk_document output for datasets/chunking/docs/quality/inspection-failures.md; chunk count comparison and token counts are from the same run.",
        )
    )
    write_svg(
        "fig-6-overlap-cascade.svg",
        width,
        height,
        "The overlap cascade in fixed-token 128/16",
        "A byte-range diagram of twelve fixed-128/16 passage windows that all end at the same boundary, with eleven tiny windows.",
        "".join(body),
    )


def build_figure_4(report: dict, configs: dict[str, dict]) -> None:
    metrics = [
        ("passage", "recall_at_1", "Passage Recall@1"),
        ("passage", "recall_at_5", "Passage Recall@5"),
        ("passage", "mrr_at_10", "Passage MRR@10"),
    ]
    width, height = 1500, 560
    body = [header(width, "Passage-level retrieval quality", "Mean across 25 answerable queries; higher is better.")]
    body.append(
        legend(
            36,
            102,
            [("Semantic", SEMANTIC), ("BM25", BM25), ("Hybrid", HYBRID)],
        )
    )
    labels = [SHORT_LABEL[c] for c in CONFIG_ORDER]
    for panel_index, (_scope, metric, title) in enumerate(metrics):
        series = []
        for method, label, color in [
            ("semantic", "Semantic", SEMANTIC),
            ("bm25", "BM25", BM25),
            ("hybrid", "Hybrid", HYBRID),
        ]:
            series.append(
                (
                    label,
                    color,
                    [config_metric(configs, config, method, "passage", metric) for config in CONFIG_ORDER],
                )
            )
        body.append(
            bar_panel(
                36 + panel_index * 478,
                122,
                450,
                360,
                title,
                labels,
                series,
                y_max=1.0,
                y_ticks=[0.0, 0.2, 0.4, 0.6, 0.8, 1.0],
                label_values=False,
            )
        )
    body.append(
        text(
            36,
            520,
            "F = fixed-token; H = heading-aware.  H 254/32 was requested as 256/32 and reduced to the model's 254 content-token maximum.",
            size=10.5,
            fill=MUTED,
        )
    )
    body.append(
        footer(
            width,
            height,
            "Source: benchmarks/chapter-11-chunking.json. Metrics use the passages returned in the top 10.",
        )
    )
    write_svg(
        "fig-3-passage-quality.svg",
        width,
        height,
        "Passage-level retrieval quality for the five chunking configurations",
        "Grouped bar charts of passage Recall@1, Recall@5 and MRR@10 for semantic, BM25 and hybrid retrieval.",
        "".join(body),
    )


def build_figure_5(report: dict, configs: dict[str, dict]) -> None:
    width, height = 1320, 520
    body = [header(width, "The measured effect of 16-token overlap", "Changes are relative to the same strategy with zero overlap.")]
    r1_delta = {
        "fixed": [],
        "heading": [],
    }
    for strategy, zero_config, overlap_config in [
        ("fixed", "fixed-128-0", "fixed-128-16"),
        ("heading", "heading-128-0", "heading-128-16"),
    ]:
        for method in ["semantic", "bm25", "hybrid"]:
            r1_delta[strategy].append(
                (
                    config_metric(configs, overlap_config, method, "passage", "recall_at_1")
                    - config_metric(configs, zero_config, method, "passage", "recall_at_1")
                )
                * 100
            )
    body.append(
        legend(
            36,
            102,
            [("Fixed 128/0 → 128/16", FIXED), ("Heading 128/0 → 128/16", HEADING)],
        )
    )
    body.append(
        bar_panel(
            36,
            122,
            620,
            340,
            "Change in passage Recall@1 (percentage points)",
            ["Semantic", "BM25", "Hybrid"],
            [
                ("Fixed", FIXED, r1_delta["fixed"]),
                ("Heading", HEADING, r1_delta["heading"]),
            ],
            y_min=-30,
            y_max=10,
            y_ticks=[-30, -20, -10, 0, 10],
            label_values=True,
            value_format="{:+.1f}",
            value_size=9,
            zero_line=True,
            bar_width_max=32,
        )
    )
    duplicate_series = []
    for method, label, color in [
        ("semantic", "Semantic", SEMANTIC),
        ("bm25", "BM25", BM25),
        ("hybrid", "Hybrid", HYBRID),
    ]:
        duplicate_series.append(
            (
                label,
                color,
                [
                    configs[config]["metrics"]["overall"][method]["duplicate_documents_top5"]["mean_per_query"]
                    for config in CONFIG_ORDER
                ],
            )
        )
    body.append(
        text(690, 114, "Mean duplicate document occurrences in top five", size=13.5, weight="700")
    )
    # A compact legend for the duplicate panel.
    body.append(legend(690, 137, [("Semantic", SEMANTIC), ("BM25", BM25), ("Hybrid", HYBRID)], size=10))
    body.append(
        bar_panel(
            690,
            150,
            594,
            310,
            "",
            [SHORT_LABEL[c] for c in CONFIG_ORDER],
            duplicate_series,
            y_max=3.2,
            y_ticks=[0, 1, 2, 3],
            label_values=False,
            x_label_size=8,
        )
    )
    body.append(
        footer(
            width,
            height,
            "Source: benchmarks/chapter-11-chunking.json. Duplicate occurrences are counted per query across all 29 queries; top five passages.",
        )
    )
    write_svg(
        "fig-4-overlap-effects.svg",
        width,
        height,
        "Measured effects of 16-token overlap",
        "A bar chart of passage Recall@1 changes and a grouped bar chart of duplicate document occurrences for the five configurations.",
        "".join(body),
    )


def build_figure_6(report: dict, configs: dict[str, dict]) -> None:
    width, height = 1380, 470
    body = [header(width, "Collection size and index construction cost", "All measurements use the 10-document, 29-query public evaluation collection.")]
    labels = [SHORT_LABEL[c] for c in CONFIG_ORDER]
    colors = [CONFIG_COLOR[c] for c in CONFIG_ORDER]
    body.append(
        simple_bar_panel(
            36,
            105,
            420,
            300,
            "Passages",
            labels,
            [configs[c]["passage_count"] for c in CONFIG_ORDER],
            colors,
            y_max=80,
            y_ticks=[0, 20, 40, 60, 80],
            value_format="{:.0f}",
            x_label_size=8.2,
        )
    )
    body.append(
        simple_bar_panel(
            480,
            105,
            420,
            300,
            "Index build (ms)",
            labels,
            [configs[c]["index_build_ms"] for c in CONFIG_ORDER],
            colors,
            y_max=5000,
            y_ticks=[0, 1000, 2000, 3000, 4000, 5000],
            value_format="{:.0f}",
            x_label_size=8.2,
        )
    )
    body.append(
        simple_bar_panel(
            924,
            105,
            392,
            300,
            "Estimated passage payload (KB)",
            labels,
            [configs[c]["estimated_passage_payload_bytes"] / 1024 for c in CONFIG_ORDER],
            colors,
            y_max=180,
            y_ticks=[0, 50, 100, 150],
            value_format="{:.0f}",
            x_label_size=8.2,
        )
    )
    body.append(
        text(
            36,
            435,
            "Model loading is excluded. Index build includes chunking, embedding, BM25 and hybrid index construction. Payload = passage text + float32 embeddings + serialized metadata.",
            size=10.5,
            fill=MUTED,
        )
    )
    body.append(
        text(
            36,
            451,
            "F = fixed-token; H = heading-aware.  H 254/32 was requested as 256/32 and reduced to 254 content tokens.",
            size=10.5,
            fill=MUTED,
        )
    )
    write_svg(
        "fig-5-index-cost.svg",
        width,
        height,
        "Collection size and index construction cost",
        "Bar charts of passage counts, index build times and estimated passage payloads for the five configurations.",
        "".join(body),
    )


def build_figure_7(report: dict, configs: dict[str, dict]) -> None:
    width, height = 1320, 500
    body = [header(width, "Identifier detection and identifier-bearing provenance", "Identifier detection accuracy was 1.000 for every configuration across the 12 present/absent identifier queries.")]
    labels = [SHORT_LABEL[c] for c in CONFIG_ORDER]
    colors = [CONFIG_COLOR[c] for c in CONFIG_ORDER]
    exact_r1 = [
        configs[c]["metrics"]["by_category"]["exact_identifier"]["hybrid"]["passage"]["recall_at_1"]
        for c in CONFIG_ORDER
    ]
    body.append(
        simple_bar_panel(
            36,
            120,
            610,
            300,
            "Hybrid exact-identifier passage Recall@1",
            labels,
            exact_r1,
            colors,
            y_max=1.0,
            y_ticks=[0.0, 0.25, 0.5, 0.75, 1.0],
            value_format="{:.2f}",
            value_size=10,
            x_label_size=8.5,
        )
    )
    outside = [
        config_identifier_metric(configs, c, "hybrid_identifier_results_outside_labeled_sections")
        for c in CONFIG_ORDER
    ]
    body.append(
        simple_bar_panel(
            682,
            120,
            602,
            300,
            "Identifier-bearing hybrid results outside labeled sections",
            labels,
            outside,
            colors,
            y_max=12,
            y_ticks=[0, 3, 6, 9, 12],
            value_format="{:.0f}",
            value_size=10,
            x_label_size=8.5,
        )
    )
    body.append(
        text(
            36,
            444,
            "Detecting an identifier is not the same as ranking the section that gives it the right context. The right panel counts returned results, not queries.",
            size=10.5,
            fill=MUTED,
        )
    )
    body.append(
        text(
            36,
            460,
            "F = fixed-token; H = heading-aware.  H 254/32 was requested as 256/32 and reduced to 254 content tokens.",
            size=10.5,
            fill=MUTED,
        )
    )
    body.append(
        footer(
            width,
            height,
            "Source: benchmarks/chapter-11-chunking.json.",
        )
    )
    write_svg(
        "fig-7-identifier-context.svg",
        width,
        height,
        "Identifier detection and identifier-bearing section provenance",
        "Bar charts of hybrid exact-identifier passage Recall@1 and identifier-bearing results outside labeled sections.",
        "".join(body),
    )


def main() -> None:
    report, configs = load_benchmark()
    build_figure_1()
    build_figure_2()
    build_figure_3()
    build_figure_4(report, configs)
    build_figure_5(report, configs)
    build_figure_6(report, configs)
    build_figure_7(report, configs)
    print("Wrote figures 1-7 to", CHART_DIR)


if __name__ == "__main__":
    main()
