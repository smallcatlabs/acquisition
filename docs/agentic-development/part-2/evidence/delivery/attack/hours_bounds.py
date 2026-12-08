import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
"""Bounds on the case's hour shares (5c) given its untied hours, and one re-allocation under a path rule.
Inputs: the case's own hour totals (weigh-output.txt, lines 'OWNER CLOCK HOURS') and retie_paths-output.txt.
Re-allocation assumption (crude, stated): the 73.9 h of untied governance-only commits follow their commits, so the
share re-tied by the path rule moves in proportion to commits per class. Output: hours_bounds-output.txt."""
import re
C = os.path.join(EVIDENCE, 'delivery')
txt = open(C + '/weigh-output.txt').read().split('OWNER CLOCK HOURS')[1].split('BY ISO WEEK')[0]
h = {m.group(1): float(m.group(2)) for m in re.finditer(r'^\s+(\S+(?:-\w+\))?|\(\S+\)|\(no commit\))\s+([\d.]+) h', txt, re.M)}
h = {k.strip(): v for k, v in h.items()}
T = sum(h.values()); out = ['hours read: %s total %.1f' % (h, T)]
outw = sum(h[k] for k in ('WIN', 'CLI', 'AGT', 'ANY', 'SAFE')); gov = h['(unassigned-governance)']; oth = h['(unassigned-other)']; nc = h['(no commit)']
mach = h['NONE'] + gov
out.append('case rule: machinery (NONE + untied governance) %.1f (%.0f%%); outward %.1f (%.0f%%); pages+window %.1f (%.0f%%)' % (mach, 100*mach/T, outw, 100*outw/T, h['WIN'], 100*h['WIN']/T))
out.append('bounds if every untied-other and no-commit hour went one way: machinery %.0f%%..%.0f%%; outward %.0f%%..%.0f%%; pages+window %.0f%%..%.0f%%' % (
    100*mach/T, 100*(mach+oth+nc)/T, 100*outw/T, 100*(outw+oth+nc)/T, 100*h['WIN']/T, 100*(h['WIN']+oth+nc)/T))
rt = open(C + '/attack/retie_paths-output.txt').read()
d = eval(re.search(r're-tied by class: (\{.*\})', rt).group(1)); n = sum(d.values())
mv = {k: gov * v / n for k, v in d.items()}
mach2 = h['NONE'] + mv['NONE'] + mv['untied']; outw2 = outw + sum(mv[k] for k in ('WIN', 'CLI', 'AGT', 'ANY', 'SAFE')); win2 = h['WIN'] + mv['WIN']
out.append('path rule (briefs/reviews files name their step): machinery %.1f (%.0f%%); outward %.1f (%.0f%%); pages+window %.1f (%.0f%%)' % (mach2, 100*mach2/T, outw2, 100*outw2/T, win2, 100*win2/T))
open(C + '/attack/hours_bounds-output.txt', 'w').write('\n'.join(out) + '\n'); print('\n'.join(out))
