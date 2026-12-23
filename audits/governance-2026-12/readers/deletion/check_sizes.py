"""Bytes of each numbered check in arch-check.sh and docs-check.sh, cut at their '# ---- ' headings."""
import re
for f in ["tools/arch-check.sh","tools/docs-check.sh"]:
    p=re.split(r"\n(?=# ---- )",open(f).read()); print(f,"header",len(p[0].encode()))
    for x in p[1:]: print("  ",x.split("\n")[0][7:70],len(x.encode()))
