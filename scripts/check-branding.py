"""Fails when an upstream brand name appears outside the files that must keep legal attribution.

Usage: python3 scripts/check-branding.py
"""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PATTERN = re.compile(r"anarlog|fastrepl|hyprnote", re.IGNORECASE)

# License texts, notices and provenance records name the original authors on purpose.
ALLOWED_NAMES = {"LICENSE", "NOTICE.md", "LICENSING.md", "PROVENANCE.md", "README.md"}
ALLOWED_PATHS = {
    "scripts/check-branding.py",
    # Provenance comments for code ported from the upstream project's earlier product.
    "crates/transcript/src/meeting_speakers.rs",
    "tools/meeting-capture/README.md",
    # Phonetic dictation fixtures ("fast ripple" -> company name).
    "crates/dictation-core/src/corrections.rs",
}


def tracked_files():
    out = subprocess.run(
        ["git", "ls-files", "-z"], cwd=ROOT, check=True, capture_output=True
    ).stdout
    return [p for p in out.decode().split("\0") if p]


def main():
    problems = []
    for rel in tracked_files():
        path = ROOT / rel
        if path.name in ALLOWED_NAMES or rel in ALLOWED_PATHS or path.name.startswith("LICENSE"):
            continue
        if PATTERN.search(rel):
            problems.append(f"{rel}: brand name in path")
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        for number, line in enumerate(text.splitlines(), 1):
            if PATTERN.search(line):
                problems.append(f"{rel}:{number}: {line.strip()[:120]}")
    if problems:
        print("Upstream brand names found outside attribution files:")
        print("\n".join(problems))
        sys.exit(1)
    print("Branding check passed.")


if __name__ == "__main__":
    main()
