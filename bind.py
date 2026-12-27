"""Build offline folio. Run only after the reference and Rust snapshots agree."""
from pathlib import Path as P
from base64 import b64encode
import json, re,subprocess, tempfile
def read(x):return P(x).read_text(encoding='utf8')
def b64(x):return b64encode(P(x).read_bytes()).decode('ascii')
lean=read('proofs/Ninth.lean')
# Verify our deliberately mistyped pitch against the exact same theorems.
with tempfile.TemporaryDirectory(dir='target') as d:
 folder=P(d).resolve()
 f=bytearray.fromhex(read('proofs/rust4.hex'));i=0
 for b in range(1,94):
  n=int.from_bytes(f[i+5:i+7],'big');i+=7
  if b<93:i+=6*n
 k=next(i+6*j+3 for j in range(n) if f[i+6*j]==34)
 assert f[k]==54;f[k]=53
 (folder/'fault.hex').write_text(f.hex())
 test=lean.replace('include_str "', 'include_str "../../proofs/').replace('../../proofs/rust4.hex','fault.hex')
 (folder/'fault.lean').write_text(test,encoding='utf8')
 failed=subprocess.run(['lean',str(folder/'fault.lean')],capture_output=True,encoding='utf8')
 errs=failed.stdout+failed.stderr
 assert failed.returncode!=0 and errs.count('is false')==4,errs
 errs=re.sub('.*fault.lean:', 'Ninth.lean:',errs)
 P('proofs/negative-test.txt').write_text(errs,encoding='utf8')
parts=[json.loads('['+read(f'src/score/m{i}.rs').split('=&[')[1].split('];')[0]+']') for i in range(1,5)]
s=read('ui/folio.html').replace('__TEXT_EN__',read('ui/en.json'))
assert len(re.findall('^theorem ',lean,re.M))==28
for k,v in {'__PORTRAIT__':b64('ui/Beethoven.jpg'),'__WASM__':b64('target/wasm32-unknown-unknown/release/beethoven.wasm'),'__LEAN__':json.dumps(lean),'__FAIL__':json.dumps(errs),'__PARTS__':json.dumps(parts)}.items():s=s.replace(k,v)
notice = read('NOTICE') + '\n' + read('LICENSE') + '\n' + read('edition/NOTICE')
s=s.replace('</title>', '</title>\n<!--\n'+notice+'\n-->', 1)
P('Beethoven.html').write_text(s,encoding='utf8')
