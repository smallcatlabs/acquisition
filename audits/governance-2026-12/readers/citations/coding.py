#!/usr/bin/env python3
"""Hand coding of every ruling from the sentences read (strong.tsv's best five each, then a second search
for those that had none). 2 = something else moved because of the ruling (a finding stood on it, work was
refused, stopped, dropped or rebuilt). 1 = weighed as a permission or a reason, or the ruling itself gave
way. 0 = only named. evidence = the commit, saved review's commit, or issue."""
import os
Y="""C1 #199;C3 2b27552b;C11 1c43a6f5b;C14 ed8523ea;C16 ab87eb9d;C23 acd21b7d;C24 a47922ac;C25 0f991926;C26 0f991926;C31 6e4059e7;C35 9cb2086;C38 d44982c3;C40 b3d59736;C45 a3d45645;C46 b3515750;C47 16c476d;C49 #66;C50 b7a0aa7;C53 aad867464;C54 #205;C59 5a52f21;C61 d44982c3;C65 eef332f6;C70 06197271;C76 #78;C79 #489;C84 4a74bd6;C85 51700f4;C87 b3ab68f0f;C93 ed1b5446;C94 c0b3ce8;C96 f81ecfa85;C99 44690900;C100 f38fb800;C106 #31;C111 45eb1cda;C113 f38fb800;C115 046cd6f1;C116 8e0baadb;C117 22da997e;C118 c0af433;C121 b44cace;C122 4edbb709;C124 a817ce90;C125 #112;C127 04eb4ff;C129 0bdad77b;C133 #59;C134 acd21b7d;C137 a0bb6ab;C138 c1ec1411;C143 39119609;C144 66dcda7b;C145 0a8969c6;C146 5bed4bc;C148 9009af8f;C149 d7cee723;C151 69dd70a;C153 81c4ce7;C154 82a576d;C156 d3123306;C158 cae1b435;C163 #256;C164 288501fb;C165 69910e6;C167 6f08dc35;C170 #441;C171 81c5fca;C172 740f8fe8;C174 0d6693f;C175 f2d6dcb;C176 #522;C177 acd21b7d;C179 d8852680;C182 51f2e4f9;C183 7795a78f;C185 ad556783;C187 193a712;C189 0d3d73dc;C190 34007fe8;C191 368c6cef;C192 8b9bd11;C193 5aabbd21;C195 33f9e9e0;C200 b877d4a73;C201 2509e32f;C206 e4bd641;C213 c240fdf12;C216 6cae090e;C222 bcabc885;C227 07fe129;C228 07d3bb4d;C232 582cd72;C234 379da3ce;C235 591f284f;C236 591f284f"""
O="""C6 9bf08e4;C7 #56;C10 #116;C12 #94;C13 #458;C15 56913f06;C19 #66;C20 8f0e7a80;C22 c4538c86;C27 #369;C28 ccb5c360;C29 #62;C30 #62;C32 #65;C34 3e8cd779;C37 5fa01f91;C39 a2249f2e;C42 ef0c8ac8;C44 beed21e2;C48 6b6d0df;C51 #74;C52 #224;C58 #473;C60 #560;C63 #29;C64 20234cf9;C66 01cdf86;C72 f21bb35e;C82 7df3258;C83 #293;C86 ee1f398;C88 3db9087e;C90 47c9ba8;C92 aa64dd3;C101 #185;C102 f81ecfa85;C107 #31;C108 31d8a9f;C110 #285;C119 ccc2765;C120 #324;C126 cc1bc9c;C130 5f534a8c;C132 #457;C135 #456;C136 #71;C139 #597;C147 b3fc1ace;C157 4f8b1984;C159 d5020b6;C160 dd16d117;C162 #327;C168 4ef5dd50;C169 #231;C173 1423eec6;C178 2194af4;C180 7795a78f;C186 #241;C194 #326;C202 #598;C207 #404;C214 03cfe56;C218 34007fe8;C219 #595;C220 c4538c86;C223 34007fe8;C226 2778bd4;C229 7404f51;C233 99e3d02"""
import subprocess
def full(e):
    return e if e.startswith('#') else subprocess.run(['git','rev-parse','--short=9',e[:7]],capture_output=True,text=True).stdout.strip()
c={}
for code,t in((2,Y),(1,O)):
    for x in t.split(';'):
        k,e=x.split(); assert k not in c,k; c[k]=(code,full(e))
c['C98']=(1,'500e4468')
with open(os.path.dirname(os.path.abspath(__file__))+'/coding.tsv','w') as f:
    f.write('id\tcode\tevidence\n')
    for n in range(1,238): k='C%d'%n; f.write('%s\t%s\t%s\n'%(k,*c.get(k,(0,''))))
import collections; print(collections.Counter(c.get('C%d'%n,(0,))[0] for n in range(1,238)))
