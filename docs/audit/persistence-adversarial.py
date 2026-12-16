"""Isolated cache-integrity and ambiguous-rename audit; run at repository root."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path.cwd()
binary = root / 'backend/target/release/semanticbench'
with tempfile.TemporaryDirectory(prefix='semanticbench-audit-') as tmp:
    base = Path(tmp); docs = base / 'docs'; cache = base / 'cache'; docs.mkdir()
    duplicate = '# Duplicate\n\nThe same synthetic source text.\n'
    (docs / 'a.md').write_text(duplicate)
    (docs / 'b.md').write_text(duplicate)
    (docs / 'unique.md').write_text('# Unique\n\nInspect ABC-123 seal.\n')
    env = os.environ.copy()
    env.update(HF_HOME=str(root / 'reference-python/.cache/huggingface'), HF_HUB_OFFLINE='1', DOCUMENT_SOURCE='directory', DOCUMENT_ROOT=str(docs), DATASET_NAME='audit-synthetic', DIRECTORY_INDEX_DIR=str(cache), PORT='18083')
    def cmd(*args, mode='auto'):
        e = dict(env, DIRECTORY_INDEX_MODE=mode)
        return subprocess.run([str(binary), *args], cwd=root / 'backend', env=e, capture_output=True, text=True, timeout=40)
    built = cmd('index', 'rebuild'); assert built.returncode == 0, built.stderr[-1000:]
    entry = next(x for x in cache.iterdir() if x.is_dir()); pointer = entry / 'current.json'
    before = pointer.read_bytes(); gen = entry / json.loads(before)['generation']; backup = base / 'backup'; shutil.copytree(entry, backup)
    (docs / 'a.md').rename(docs / 'renamed.md')
    result = cmd('index', 'plan'); assert result.returncode == 0, result.stderr[-500:]
    plan = json.loads(result.stdout); counts = plan['document_changes']
    print('ambiguous rename:', {k: counts[k] for k in ('renamed', 'added', 'deleted')})
    assert counts['renamed'] == 0 and counts['added'] == 1 and counts['deleted'] == 1
    (docs / 'renamed.md').rename(docs / 'a.md')
    def restore():
        shutil.rmtree(entry); shutil.copytree(backup, entry)
    def rewrite_manifest(m):
        raw = json.dumps(m, separators=(',', ':')).encode(); (gen / 'manifest.json').write_bytes(raw)
        p = json.loads(pointer.read_text()); p['manifest_sha256'] = hashlib.sha256(raw).hexdigest(); pointer.write_text(json.dumps(p))
    def rejected(label):
        r = cmd(mode='cache-only'); print(label, 'exit', r.returncode, 'cache-only rejected', 'cache-only' in r.stderr.lower()); assert r.returncode != 0 and 'cache-only' in r.stderr.lower()
    # Rehash altered catalog and manifest so semantic validation, not just checksum, is exercised.
    catalog = gen / 'document_catalog.json'; c = json.loads(catalog.read_text()); c['documents'][0]['passage_count'] += 1
    raw = json.dumps(c, separators=(',', ':')).encode(); catalog.write_bytes(raw)
    m = json.loads((gen / 'manifest.json').read_text()); m['files']['document_catalog']['bytes'] = len(raw); m['files']['document_catalog']['sha256'] = hashlib.sha256(raw).hexdigest(); rewrite_manifest(m)
    rejected('rehashed inconsistent document catalog'); restore()
    m = json.loads((gen / 'manifest.json').read_text()); m['compatibility']['model']['revision'] = 'invalid-revision'; rewrite_manifest(m)
    rejected('rehashed incompatible model revision'); restore()
    p = json.loads(pointer.read_text()); p['generation'] = '../escape'; pointer.write_text(json.dumps(p))
    rejected('invalid current generation path'); restore()
    # A live lock must prevent replacement without changing the valid current pointer.
    (entry / '.build.lock').write_text(f'{os.getpid()}\n0\n')
    blocked = cmd('index', 'rebuild'); print('blocked replacement exit', blocked.returncode, 'pointer preserved', pointer.read_bytes() == before)
    assert blocked.returncode != 0 and 'another directory index build is in progress' in blocked.stderr and pointer.read_bytes() == before
    (entry / '.build.lock').unlink(missing_ok=True)
print('all adversarial checks passed')
