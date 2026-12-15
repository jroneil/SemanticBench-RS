#!/usr/bin/env python3
"""Create the deterministic 100-document percentage collection.

Each generated document is a small, unique fictional procedure with its own
path, title, body and exact identifier. The existing 20-document source
collection (including its deliberate duplicate content) remains the frozen
qualitative fixture; the generated collection supplies enough documents for
1%, 5%, 10%, 25%, 50% and 100% change fractions.
"""
from pathlib import Path
import shutil
import sys

HERE = Path(__file__).resolve().parent


def content(index: int) -> str:
    return (
        f"# Generated Procedure {index:03d}\n\n"
        "## Procedure\n\n"
        f"This generated manufacturing procedure {index:03d} uses identifier "
        f"GEN-{index:03d} and the shared lot review process. Record the "
        "inspection result, the approved disposition and the container location.\n"
    )


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: generate_100.py <output-directory>", file=sys.stderr)
        return 2
    target = Path(sys.argv[1])
    if target.exists():
        shutil.rmtree(target)
    (target / "generated").mkdir(parents=True)
    for index in range(100):
        (target / "generated" / f"doc-{index:03d}.md").write_text(content(index))
    print(f"wrote 100 documents to {target}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
