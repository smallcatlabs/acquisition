"""Split a rustfmt'd Rust file into items: an item starts at a fn/struct/enum/impl/mod/const/static/
type/trait line (with its leading doc and attribute lines) and ends at the first later line that is
exactly its indentation followed by `}` (or `};`, `});`), or at its own line if it ends with `;`.
Nested items inside impl/mod/trait are listed too, one level deeper."""
import re, subprocess, sys
ITEM = re.compile(r'^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:unsafe\s+)?(fn|struct|enum|impl|mod|const|static|type|trait)\b\s*(?:<[^>]*>\s*)?([A-Za-z_][A-Za-z0-9_]*)?')
def items(text):
    lines = text.split("\n"); out = []
    def scan(lo, hi, depth):
        i = lo
        while i < hi:
            m = ITEM.match(lines[i])
            if m and not lines[i].lstrip().startswith("//"):
                ind = m.group(1); kind = m.group(2); name = m.group(3) or ""
                k = i - 1
                while k >= lo and (lines[k].lstrip().startswith("///") or lines[k].lstrip().startswith("#[")):
                    k -= 1
                start = k + 1
                j = i
                # one-line item or item whose header spans lines until '{' or ';'
                while j < hi and not (lines[j].rstrip().endswith("{") or lines[j].rstrip().endswith(";") or lines[j].rstrip().endswith("}")):
                    j += 1
                if j < hi and lines[j].rstrip().endswith("{"):
                    e = j + 1
                    while e < hi and not re.fullmatch(re.escape(ind) + r"\}[;),]*", lines[e].rstrip()):
                        e += 1
                    end = min(e, hi - 1)
                else:
                    end = j
                if kind == "impl": name = lines[i].strip()[:70]
                out.append((start + 1, end + 1, depth, kind, name))
                if kind in ("impl", "mod", "trait"):
                    scan(i + 1, end, depth + 1)
                i = end + 1
            else:
                i += 1
    scan(0, len(lines), 0)
    return out
if __name__ == "__main__":
    text = subprocess.run(["git", "show", f"HEAD:{sys.argv[1]}"], capture_output=True, text=True, check=True).stdout
    for s, e, d, k, nm in items(text):
        print(f"{s}\t{e}\t{e-s+1}\t{'  '*d}{k} {nm}")
