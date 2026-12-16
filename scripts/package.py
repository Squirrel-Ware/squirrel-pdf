"""Produce the Core executable and a CycloneDX inventory."""
import json, hashlib, sys, re, tomllib, shutil
from pathlib import Path
root = Path(__file__).resolve().parents[1]
dest = Path(sys.argv[1] if len(sys.argv)>1 else 'dist').resolve()
dest.mkdir(parents=True,exist_ok=True)
version = tomllib.loads((root/'Cargo.toml').read_text())['package']['version']
stem = f'Squirrel-PDF-{version}'
exe = root/'target/x86_64-pc-windows-msvc/release/squirrel-pdf.exe'
allowed = {
    f'{stem}-Setup-x64.exe',
    f'{stem}-Core-x64.exe',
    f'{stem}.cdx.json',
    'SHA256SUMS.txt',
    'COMMIT.txt',
}
unexpected = sorted(p.name for p in dest.iterdir() if p.name not in allowed)
if unexpected:
    raise RuntimeError(f"Unexpected distribution files: {unexpected}")

shutil.copyfile(exe,dest/f'{stem}-Core-x64.exe')

items = []
def component(name,v,kind='library',sha=None,ecosystem=None):
    item = dict(type=kind,name=name,version=v)
    if sha:item['hashes']=[{'alg':'SHA-256','content':sha}]
    if ecosystem:item['purl']=f'pkg:{ecosystem}/{name}@{v}'
    items.append(item)
for row in tomllib.loads((root/'Cargo.lock').read_text())['package']:
    if 'checksum' in row:component(row['name'],row['version'],sha=row['checksum'],ecosystem='cargo')
for line in (root/'installer/requirements-win.lock').read_text().splitlines():
    if not line or line.startswith('#'):continue
    name,ver,sha=re.fullmatch(r'(.+)==(\S+)\s+--hash=sha256:(\w+)',line).groups()
    component(name.replace('_','-'),ver,sha=sha,ecosystem='pypi')
src=(root/'installer/runtime.py').read_text()
component("CPython",re.search(r'python-([\d.]+)-embed',src)[1],"application",re.search(r'DIGEST = "(\w+)"',src)[1])
for lib,v in [('PDF.js','6.5.438'),('Tesseract.js','6.0.1'),('Tesseract.js-core','6.1.2')]:
    component(lib,v)
for folder in [root/'ui',root/'studio']:
    for f in sorted(folder.rglob('*')):
        if f.is_file() and '__pycache__' not in f.parts:
            component(f.relative_to(root).as_posix(),version,'file',hashlib.sha256(f.read_bytes()).hexdigest())
bom=dict(bomFormat='CycloneDX',specVersion='1.5',version=1,
         metadata=dict(component=dict(type='application',name='Squirrel PDF',version=version)),components=items)
(dest/f'{stem}.cdx.json').write_text(json.dumps(bom,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(len(items),'SBOM entries')
def digest(path):
    with path.open('rb') as file:return hashlib.file_digest(file,'sha256').hexdigest()
(dest/'SHA256SUMS.txt').write_text(''.join(f'{digest(p)}  {p.name}\n' for p in sorted([
    dest/f'{stem}-Setup-x64.exe',
    dest/f'{stem}-Core-x64.exe',
    dest/f'{stem}.cdx.json'
]) if p.is_file()),encoding='ascii')
