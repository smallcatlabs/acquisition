"""What the table generators share: a TOML string, how a generated table is
checked or written, and the size words two of them name bases with."""

import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The class table's rule 4: the size words of a class whose bases the API
# names with a size the export does not print, each followed by a space and
# the export's name. The evidence is the sitting of 2026-11-17
# (search/pseudo-stats/MANIFEST.md): of the 50 Viscera the searches z05 to z09
# fetched, 35 are `Lesser `, 1 `Greater ` and 14 plain, each the base of the
# export once the word is off, under the leaf its tag names.
SIZES = {"Viscera": ("Lesser", "Greater")}


def toml_str(s):
    out = s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
    if any(ord(c) < 0x20 or ord(c) == 0x7F for c in out):
        sys.exit(f"{s!r}: a control character this writer does not escape")
    return '"' + out + '"'


def settle(path, text, gives):
    """Under `--check`, stop unless the file is `text`, byte for byte; else
    write it. Whether it was written."""
    shown = os.path.relpath(path, ROOT)
    if "--check" not in sys.argv[1:]:
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(f"wrote   {shown}")
        return True
    if not os.path.exists(path) or open(path, encoding="utf-8", newline="").read() != text:
        sys.exit(f"{path} differs from what {gives}: regenerate and review the diff")
    print(f"ok      {shown} is what {gives}")
    return False
