"""Compile CC0 OpenScore (Litolff, plate 2773) MusicXML into editable Rust.
No alignment recording or thematic annotations are used.
One quarter note = 24 ticks. See src/lib.rs for record layout.
"""
from pathlib import Path
import zipfile,xml.etree.ElementTree as ET
from collections import Counter
import os
os.chdir(Path(__file__).parent)
Path('src/score').mkdir(exist_ok=True)
Path('proofs').mkdir(exist_ok=True)
def write(n):
 z=zipfile.ZipFile(f'edition/{n}.mxl')
 root=ET.fromstring(z.read(next(s for s in z.namelist() if s.endswith('.xml') and not s.startswith('META'))))
 pp=root.findall('part')
 names=[q.findtext('part-name') for q in root.findall('part-list/score-part')]
 assert all(len(p)==len(pp[0]) for p in pp)
 nb=len(pp[0]); events=[[] for _ in range(nb)]; bars=[None]*nb
 for j,p in enumerate(pp):
  tr=0; v=69; q=0
  for b,m in enumerate(p):
   t=mx=prev=0
   for e in m:
    if e.tag=='attributes':
     if e.find('divisions') is not None:
      div=int(e.findtext('divisions'));assert 24%div==0;scale=24//div
     if (a:=e.find('transpose')) is not None:
      tr=int(a.findtext('chromatic'))+12*int(a.findtext('octave-change','0'))
     if (a:=e.find('time')) is not None:
      num=int(a.findtext('beats'));den=int(a.findtext('beat-type'))
    if e.tag=='direction':
     for a in e.findall('sound'):
      if 'tempo' in a.attrib:q=int(float(a.get('tempo')))
      if 'dynamics' in a.attrib:v=min(120,max(18,round(float(a.get('dynamics'))*.91)))
    if e.tag in ['backup','forward']:
     t+=(-1 if e.tag=='backup' else 1)*int(e.findtext('duration'))*scale
    if e.tag=='note':
     dur=int(e.findtext('duration','0'))*scale
     chord=e.find('chord') is not None
     if not chord:prev=t;t+=dur
     pitch=0
     if (a:=e.find('pitch')) is not None:
      pitch=12*(1+int(a.findtext('octave')))+int(float(a.findtext('alter','0')))+tr+[0,2,4,5,7,9,11]['CDEFGAB'.index(a.findtext('step'))]
     if e.find('unpitched') is not None:pitch={20:81,21:49,22:36}[j]
     flags=int(e.findtext('voice','1'))-1
     assert flags in (0,1,2)
     flags+=4*chord+8*(e.find("tie[@type='start']") is not None)+16*(e.find("tie[@type='stop']") is not None)
     flags+=32*(e.find('.//staccato') is not None or e.find('.//staccatissimo') is not None)
     flags+=64*(e.findtext('notehead')=='none')+128*(e.find('.//tremolo') is not None)
     vel=min(126,v+18*(e.find('.//accent') is not None or e.find('.//strong-accent') is not None))
     events[b].append((j,prev,dur,pitch,flags,vel))
    mx=max(mx,t)
   if not j:bars[b]=(num,den,mx,q)
   assert bars[b][:3]==(num,den,mx) and 0<bars[b][3]<512
 notes=[]; rows=[]; reference=bytearray()
 pitches=['C','Cs','D','Ds','E','F','Fs','G','Gs','A','As','B']
 for i,(ev,bar) in enumerate(zip(events,bars)):
  num,den,mx,q=bar
  rec=(num,den,mx,q//256,q%256,len(ev)//256,len(ev)%256)
  reference.extend(rec)
  rows.append('    Bar(%d,%d,%d,%d,%d,%d),'%(*bar,len(notes),len(ev)))
  last=-1
  for part,start,dur,p,fl,v in ev:
   reference.extend((part,start,dur,p,fl,v))
   comment=f' // {i+1} · {names[part]}' if part!=last else ''
   last=part
   key=pitches[p%12]+str(p//12-1) if p else 'R'
   notes.append(f'    N({part:2},{start:3},{dur:3},{key:>3},{fl:3},{v:3}),{comment}')
 text='// Op. 125 · '+str(n)+' · Litolff 2773 · OpenScore CC0\nuse super::*;\n'
 text+='pub static PARTS:&[&str]=&['+','.join('"'+name+'"' for name in names)+'];\n'
 text+='pub static BARS:&[Bar]=&[\n'+'\n'.join(rows)+'\n];\n'
 text+='pub static NOTES:&[N]=&[\n'+'\n'.join(notes)+'\n];\n'
 Path(f'src/score/m{n}.rs').write_text(text,encoding='utf8')
 Path(f'proofs/source{n}.hex').write_text(reference.hex(),encoding='ascii')
 print(n,len(notes),Counter(('rest' if not e[3] else 'silent' if e[4]&64 else 'grace' if not e[2] else 'note') for b in events for e in b),max(len(ev) for ev in events))
 if n==4:
  for part in [27,28,29,30,34,35]:
   print(part, next(i+1 for i,b in enumerate(events) if any(e[0]==part and e[3] and not e[4]&64 for e in b)))
  for p,first in [(34,93),(35,93),(34,117),(33,117),(31,141),(0,164)]:
   print(p,first,[(e[1],e[2],e[3]) for e in events[first-1] if e[0]==p])
for n in range(1,5):write(n)
