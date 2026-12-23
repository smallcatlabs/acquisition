import re
p='REPORT.md'; s=open(p).read()
ev='outside event'
T={n:(ev,'yes') for n in(4,5,23,24,29,31,39,40,41,159,177,311,364,415,427,428,455,457,487,502,583,631)}
T.update({28:(ev,'**no**'),263:(ev,'**no**'),431:(ev,'**no**'),503:(ev,'**no**'),584:(ev,'**no**'),632:(ev,'**no**'),
182:('another issue (#582)','yes'),390:('nothing','yes'),518:('nothing','yes'),519:('nothing','yes'),521:('nothing','yes'),
633:('not in it','–'),635:('not in it','–')})
out=[];n=0
for l in s.split('\n'):
    if l.startswith('| Issue | Waits on'): l+=' Triage: blocked by | Agree? |'
    elif l=='| --- | --- | --- | --- | --- | --- | --- |': l+=' --- | --- |'
    else:
        m=re.match(r'\| #(\d+) .*\|$',l)
        if m and l.count(' | ')>=6: a,b=T[int(m[1])]; l+=f' {a} | {b} |'; n+=1
    out.append(l)
print(n); s='\n'.join(out)
s+='''
## Against the triage (opened after the verdicts above were written)

`issue-triage.md` holds 33 of the 35; **#633 and #635** were filed after
it. I agree with what it says blocks 27 and disagree on six:

- **#431**: "outside event". Its own note says "or a step in the same
  code", and steps have been there (above).
- **#503**: "outside event". Its note names the job shape being opened,
  and `e6ce0bfea` opened it on 12-16. The owner's ruling is also owed.
- **#28, #263**: "outside event". Both wait on the owner's own word,
  which the triage's other value, "the owner", describes.
- **#584, #632**: "outside event". Their texts name no event. For #632
  the triage itself says only that the "label waits for a user".

On **#4** and **#23** I agree about what blocks them; the triage does
not say whether it has happened, and I cannot tell. On **#182** the
blocker it names, #582, is now built on `main`, unpushed. It also saw
that the "tab said by name not id" part may be filed nowhere else, and
I found the same.

## Not read, not checked

- Nothing was compiled or run; "still there" is code read by search and
  in part, never a behaviour seen. For #487 and #584 I did not read the
  code that makes the reading, only that nothing later names them.
- The owner's store, annotations and daemon log; so #23, #24 and #457
  rest on issues, ledgers and tonight's journal.
- The seats' reports and debriefs were searched for words, not read
  whole. The page and window seats logged no calls. Of the ledgers, I
  read `SEAT-LEDGER.md`'s rows and the end of `RUN-LEDGER.md`, and
  searched the rest.
- The governance study, beyond what `DEPARTMENTS.md` says of it.
- The other departments' work is unfinished; I looked at the `real`
  folder at about 00:17 and it may since hold more, #427 and #428 above
  all.
- Of the C++ app's issues I read the titles and part of #234 only.

## Patterns (mine)

- Where a wait has an "or", the second half is the one that fires, and
  nothing looks: #431 and #503.
- The label outlives the wait: #518, #519 and #521 were answered on
  2026-12-12 and keep a label that says to wait for a user.
- `trigger:user` covers at least four things here: an outside person, the
  owner's word, a thing met in use by anyone, and nothing named.
- Most of the "not fired" faults would leave no trace if met, so "nobody
  has reported it" and "nobody has met it" cannot be told apart.
'''
open(p,'w').write(s)
