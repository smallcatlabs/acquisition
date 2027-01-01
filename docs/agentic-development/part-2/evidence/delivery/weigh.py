# Reads the private session index (the folder ACQ_TRANSCRIPTS names) or the private session logs, which are not published: a reader cannot re-run this script.
import os  # added for publication: the absolute paths of the study's working folder are replaced below; see the evidence folder's README
EVIDENCE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SHARED = os.path.join(EVIDENCE, "shared")
WORK = EVIDENCE  # the study's working folder; its cases/ and evidence/ are this folder and shared/
r"""Weigh the class sheet by commits and by the owner's clock hours.

Run: python3 -I weigh.py   (reads $E via git, read-only; writes commit-units.tsv and weigh-output.txt)

Commit -> unit rule, in order:
 1. subject names a step id (steps from 2026-11-09) as a whole token (not preceded/followed by [\w-]);
    also 'close ... W1' style subjects for the window steps are caught by rule 3.
 2. a ledger row (units before 2026-11-09) lists the commit: every `x..y` range in its Commits cell
    taken as x plus rev-list x..y, and every lone 8-hex in backticks.
 3. else, in the same transcript session (commit-coverage.tsv), the unit of the next commit of that
    session that rules 1-2 assigned, if within 24 hours after.
 4. else unassigned: split by commits.tsv only_governance (governance-only paths) or not.
Owner hours: every UTC clock hour from 2026-10-27T00:42Z with at least one of his messages in a Rust
session. Each hour is split equally among the Rust sessions he messaged in that hour. A session's share is
split over the units of the commits it made, in proportion to commit count; a session that made no commit
passes its share to the sessions it launched (sessions.tsv launched_by) if they made commits; else the
share goes to 'no commit'.
"""
import csv, json, re, subprocess, collections, datetime
E = os.environ['ACQ_REPO']
S = WORK
C = EVIDENCE + '/delivery'

def git(*a):
    return subprocess.run(['git', '-C', E] + list(a), capture_output=True, text=True).stdout

sheet = list(csv.DictReader(open(C + '/class-sheet.tsv'), delimiter='\t'))
cls = {r['unit']: r['class'] for r in sheet}
commits = list(csv.DictReader(open(SHARED + '/git/commits.tsv'), delimiter='\t'))
full = {c['hash'][:8]: c for c in commits}
inrange = set(c['hash'] for c in commits)
assign = {}
how = {}
# rule 1
steps = [r['unit'] for r in sheet if r['source'] == 'step']
for c in commits:
    subj = c['subject']
    if c['step']:
        assign[c['hash']] = c['step']; how[c['hash']] = 'trailer'; continue
    hits = [s for s in steps if re.search(r'(?<![\w-])' + re.escape(s) + r'(?![\w-])', subj)]
    if hits:
        assign[c['hash']] = max(hits, key=len); how[c['hash']] = 'subject'
# window steps W1..W5 / G1 / G2 named as 'W3b' etc. in subjects
for c in commits:
    if c['hash'] in assign: continue
    m = re.search(r'\b([WG][1-5][abc]?)\b', c['subject'])
    if m and ('window' in c['subject'].lower() or 'desktop' in c['subject'].lower()):
        u = 'desktop-window-' + m.group(1).lower()
        if u in cls:
            assign[c['hash']] = u; how[c['hash']] = 'subject-W'
# rule 2: ledger rows
led = open(E + '/roadmap/LEDGER.md').read().split('\n')
ledunits = {int(r['source'].split(':')[1]): r['unit'] for r in sheet if r['source'].startswith('ledger:')}
for ln, unit in ledunits.items():
    row = led[ln - 1]
    cells = row.split('|')
    cell = cells[2] if len(cells) > 2 else row
    for a, b in re.findall(r'([0-9a-f]{7,40})\^?\.\.([0-9a-f]{7,40})', cell):
        hs = git('rev-list', a + '..' + b).split() + [git('rev-parse', a).strip()]
        for h in hs:
            if h in inrange and h not in assign:
                assign[h] = unit; how[h] = 'ledger-range'
    for h8 in re.findall(r'`([0-9a-f]{8})`', cell):
        h = git('rev-parse', '--verify', '-q', h8 + '^{commit}').strip()
        if h in inrange and h not in assign:
            assign[h] = unit; how[h] = 'ledger-hash'
# rule 3: session
cov = {r['hash']: r for r in csv.DictReader(open(os.environ['ACQ_TRANSCRIPTS'] + '/commit-coverage.tsv'), delimiter='\t')}
def ts(x): return datetime.datetime.fromisoformat(x.replace('Z', '+00:00'))
bysess = collections.defaultdict(list)
for c in commits:
    r = cov.get(c['hash'][:8])
    if r and r['session']:
        bysess[r['session']].append((ts(r['committed']), c['hash']))
for s, lst in bysess.items():
    lst.sort()
    for i, (t, h) in enumerate(lst):
        if h in assign: continue
        for t2, h2 in lst[i + 1:]:
            if t2 - t > datetime.timedelta(hours=24): break
            if h2 in assign and how[h2] != 'session':
                assign[h] = assign[h2]; how[h] = 'session'; break
def unit_of(h):
    if h in assign: return assign[h]
    return '(unassigned-governance)' if full[h[:8]]['only_governance'] in ('1', 'True', 'yes', 'true') else '(unassigned-other)'
def class_of(u):
    return cls.get(u, u)
out = []
with open(C + '/commit-units.tsv', 'w') as f:
    f.write('hash\tdate\tunit\tclass\thow\tsubject\n')
    for c in commits:
        u = unit_of(c['hash'])
        f.write('\t'.join([c['hash'][:8], c['author_date'][:10], u, class_of(u), how.get(c['hash'], '-'), c['subject'][:120]]) + '\n')
howc = collections.Counter(how.get(c['hash'], 'none') for c in commits)
out.append('commits %d; assignment by rule: %s' % (len(commits), dict(howc)))
classes = ['WIN', 'CLI', 'AGT', 'ANY', 'SAFE', 'NONE', '(unassigned-governance)', '(unassigned-other)']
# unit counts
def tab(title, counter, total):
    out.append(title)
    for k in classes + sorted(set(counter) - set(classes)):
        if counter.get(k):
            out.append('  %-26s %8.1f  %5.1f%%' % (k, counter[k], 100 * counter[k] / total))
pre = [r for r in sheet if r['source'] != 'step']; post = [r for r in sheet if r['source'] == 'step']
for name, rows in (('units before 11-09 (ledger rows)', pre), ('steps from 11-09', post), ('all units', sheet)):
    tab('UNITS: ' + name + ' n=%d' % len(rows), collections.Counter(r['class'] for r in rows), len(rows))
    tab('  of which changing what a person/agent meets (meets=Y or D): ', collections.Counter(r['class'] for r in rows if r['meets'] in ('Y', 'D')), len(rows))
cc = collections.Counter(class_of(unit_of(c['hash'])) for c in commits)
tab('COMMITS by class of their unit, n=%d' % len(commits), cc, len(commits))
cc2 = collections.Counter(class_of(unit_of(c['hash'])) for c in commits if c['author_date'][:10] >= '2026-11-09')
tab('COMMITS from 11-09, n=%d' % sum(cc2.values()), cc2, sum(cc2.values()))
# owner hours
sess = {r['session_id']: r for r in csv.DictReader(open(os.environ['ACQ_TRANSCRIPTS'] + '/sessions.tsv'), delimiter='\t')}
children = collections.defaultdict(list)
for sid, r in sess.items():
    for p in (r.get('launched_by') or '').replace(',', ';').split(';'):
        p = p.strip()
        if p:
            for full_id in sess:
                if full_id.startswith(p):
                    children[full_id].append(sid)
sess_units = collections.defaultdict(collections.Counter)
for c in commits:
    r = cov.get(c['hash'][:8])
    if r and r['session']:
        sess_units[r['session']][class_of(unit_of(c['hash']))] += 1
hours = collections.defaultdict(set)
start = ts('2026-10-27T00:42:00Z')
for l in open(os.environ['ACQ_TRANSCRIPTS'] + '/owner-messages.jsonl'):
    d = json.loads(l)
    if d['repository'] != 'rust': continue
    t = ts(d['ts'])
    if t < start: continue
    hours[t.strftime('%Y-%m-%dT%H')].add(d['session'])
hc = collections.Counter(); weekly = collections.defaultdict(collections.Counter)
for h, ss in hours.items():
    wk = datetime.datetime.strptime(h, '%Y-%m-%dT%H').isocalendar()[1]
    for s in ss:
        share = 1 / len(ss)
        cu = sess_units.get(s)
        if not cu:
            agg = collections.Counter()
            for ch in children.get(s, []):
                agg.update(sess_units.get(ch, {}))
            cu = agg
        if not cu:
            hc['(no commit)'] += share; weekly[wk]['(no commit)'] += share; continue
        tot = sum(cu.values())
        for k, v in cu.items():
            hc[k] += share * v / tot; weekly[wk][k] += share * v / tot
tot = sum(hc.values())
out.append('OWNER CLOCK HOURS (Rust, from 10-27): %d distinct hours' % len(hours))
for k in classes + ['(no commit)']:
    if hc.get(k): out.append('  %-26s %6.1f h  %5.1f%%' % (k, hc[k], 100 * hc[k] / tot))
out.append('BY ISO WEEK (hours):  ' + '  '.join(classes + ['(no commit)']))
for wk in sorted(weekly):
    out.append('  W%d ' % wk + '  '.join('%s=%.1f' % (k[:6], weekly[wk][k]) for k in classes + ['(no commit)'] if weekly[wk][k]))
open(C + '/weigh-output.txt', 'w').write('\n'.join(out) + '\n')
print('\n'.join(out))

# --- per-unit hours, and the WIN class split into the pages and the window (added after the first run)
sess_u = collections.defaultdict(collections.Counter)
for c in commits:
    r = cov.get(c['hash'][:8])
    if r and r['session']:
        sess_u[r['session']][unit_of(c['hash'])] += 1
hu = collections.Counter()
for h, ss in hours.items():
    for s in ss:
        share = 1 / len(ss)
        cu = sess_u.get(s)
        if not cu:
            agg = collections.Counter()
            for ch in children.get(s, []): agg.update(sess_u.get(ch, {}))
            cu = agg
        if not cu: hu['(no commit)'] += share; continue
        t = sum(cu.values())
        for k, v in cu.items(): hu[k] += share * v / t
with open(C + '/unit-hours.tsv', 'w') as f:
    f.write('unit\tclass\towner_hours\tcommits\n')
    cu_all = collections.Counter(unit_of(c['hash']) for c in commits)
    for u in sorted(set(hu) | set(cu_all), key=lambda u: -hu.get(u, 0)):
        f.write('%s\t%s\t%.2f\t%d\n' % (u, class_of(u), hu.get(u, 0), cu_all.get(u, 0)))
def is_window(u):
    return u.startswith('desktop') or u in ('window-412', 'frontends-408', 'frontends-410', 'frontends-433', 'frontends-471', 'frontends-480')
win = [r['unit'] for r in sheet if r['class'] == 'WIN']
wnd = [u for u in win if is_window(u)]; pg = [u for u in win if not is_window(u)]
cu_all = collections.Counter(unit_of(c['hash']) for c in commits)
print('WIN split: window units %d, %.1f h, %d commits; pages units %d, %.1f h, %d commits' % (
    len(wnd), sum(hu[u] for u in wnd), sum(cu_all[u] for u in wnd), len(pg), sum(hu[u] for u in pg), sum(cu_all[u] for u in pg)))
