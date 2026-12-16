"""Recalculate selected paper claims from committed, author-labeled evidence."""
import json
from pathlib import Path
root = Path(__file__).resolve().parents[2]
def read(name): return json.loads((root / 'benchmarks' / name).read_text())
def mrr(e, method):
    queries = [q for q in e['queries'] if q['answerable_passage']]
    return sum(next((1.0 / r['rank'] for r in q[method]['results'] if r['relevant_section']), 0.0) for q in queries) / len(queries)
p11 = read('chapter-11-chunking.json')
for e in p11['configurations']:
    if e['configuration']['id'] not in ('fixed-128-0', 'fixed-128-16', 'heading-128-0'): continue
    for method in ('semantic', 'bm25', 'hybrid'):
        actual = mrr(e, method); recorded = e['metrics']['overall'][method]['passage']['mrr_at_10']
        assert abs(actual-recorded) < 1e-12
        print('paper02', e['configuration']['id'], method, round(actual, 6))
p12 = read('chapter-12-persistence.json')['public_reproducible_results']['scenarios']
cold=p12['cold']['elapsed_ms']['median_ms']; warm=p12['warm']['elapsed_ms']['median_ms']; print('paper03 process ratio',round(cold/warm,6))
p13 = read('chapter-13-contextual-enrichment.json')
for e in p13['primary_experiments']:
    if e['collection_id'] != 'contextual' or e['configuration']['id'] not in ('A','B','C','E','F'): continue
    for method in ('semantic','bm25','hybrid'):
        actual=mrr(e,method); recorded=e['metrics']['overall'][method]['passage']['mrr_at_10']; assert abs(actual-recorded)<1e-12
        print('paper04',e['configuration']['id'],method,round(actual,6))
    h=e['metrics']['overall']['hybrid'];pr=h['procedural']; assert abs(pr['complete_top5']/pr['queries']-pr['rate_top5'])<1e-12
    print('paper04',e['configuration']['id'],'procedural top5',pr['complete_top5'],pr['queries'],'duplicates',round(h['duplicate_documents_top5']['mean_per_query'],6))
p14=read('chapter-14-incremental-indexing.json'); print('paper05 revision',p14['tested_git_revision'])
for s in p14['scenarios']:
    a=s['complete_rebuild']['total_ms']; b=s['incremental']['total_ms']; assert abs(a/b-s['speedup'])<1e-9
    assert s['correctness']['all_equal']; print('paper05',s['id'],round(a/b,4),s['embeddings']['reused'],s['embeddings']['total'])
print('Recorded labels and results were not independently generated.')
