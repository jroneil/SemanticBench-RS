# Phase 16A Git history assessment

**Starting revision:** `4212cf20e5ab9298c3fbee2ac9267fd3c09783a1` (`main`).  
**Original history:** 42 reachable commits, branch `main`, remote-tracking `origin/main`, lightweight tags `chapter-01`, `chapter-02`, `chapter-03`, `chapter-04`, `chapter-05`, `chapter-06`, `chapter-08`, and remote `origin` at the public GitHub repository. The remote advertised only `HEAD` and `refs/heads/main`; there were no remote tags or releases, 0 forks, 0 pull requests and 0 open issues (wiki enabled, not inspected). All tags point before the first content-affected commit. Two local Codex turn-diff tree refs existed; one retained unsanitized collection-name/identifier/source-path metadata. Local reflogs and 55 unreachable objects were present. All 42 commits carry one personal author/committer email; no mailmap or signatures.  
**Status:** Current tree sanitized; **historical Git contents are NOT remediated.** No history was rewritten, no branch/tag was deleted, no force-push occurred, no remote was modified and no repository visibility changed.

## What remains in history

The current tree uses anonymous placeholders, but the original commits still contain categories of private references from Phase 16's P1/P2/P3 findings:

- private project/collection names and aliases;
- private source paths, filenames and source-tree descriptions;
- private search-query text and private internal identifiers;
- private collection source fingerprints, revisions, index IDs and commit timestamps;
- private business-specific labels/descriptions;
- the personal commit author/committer email (P3).

The sanitized inventory identifies **23 of the 42 reachable commits** in the content-affected union (starting at `2980772`, through `4212cf2`). Source metadata affected 20 commits, machine-local paths 4, and the private collection identity/name 23. The current-tree inventory found the identity in **45 HEAD files / 47 paths across history**; private identifiers affected 22 files, source metadata 19 files, source paths 2 files and private queries 5 files. The seven Phase 15/16 audit, remediation and closeout commits are all affected. The private-name search identified 12 introducing commits; the generic dataset id appeared in 7 and the private release identifier in 10. Counts overlap and are not additive. Affected repository paths include the Phase 10/11/12/13/14 guides and prompts, white papers 00/02/03/04/05 and the white-paper index, RUN/BENCHMARK-METHODOLOGY, benchmark containers, chart data/generators, source/test fixtures and dataset READMEs.

## Branches, tags and refs

- **`main` and `origin/main`** both point at `4212cf2`. A content-only rewrite starting at `2980772` changes 23 commits; if the personal email is replaced, **all 42** commits change and both refs plus all seven tags need recreation.
- **Tags `chapter-01`–`chapter-06` and `chapter-08`** all point before the first content-affected commit. They can remain for a content-only rewrite, but all seven change if the email/author metadata rewrite covers all 42 commits. No remote tag or GitHub release exists; local lightweight tags must be recreated/re-pushed according to the approved plan.
- **`origin`** is the public GitHub remote. A rewrite would require a later, separately authorized force-push; this assessment did not contact or modify it.
- **Auxiliary local Codex turn-diff tree refs** existed in the source repository. One contains unsanitized 45-file collection-name and 22-file identifier/metadata content. They are local-only and were not pushed; they can retain old objects even after branch rewriting. A production remediation should explicitly audit/remove or quarantine them, coordinate with Codex/Harness maintenance, expire reflogs and verify the object store. The limited unreachable-object scan found no collection name but was not exhaustive.
- The repository is already public. The existing remote/history is therefore already exposed; this is not a pre-publication secret that can be removed by a current-tree commit.

## Recommended remediation (requires separate owner authorization)

1. **Backup first.** Create at least two independent mirror backups of the original repository (`git clone --mirror`), record refs/object counts, and verify the backup can be cloned. Preserve the old Git history/bundle for audit and rollback; do not delete the only copy.
2. **Authorize the exact replacement categories.** Use a filtered-history rewrite (for example `git filter-repo --replace-text`) with a reviewed, non-committed replacement map for private names, source paths, queries, identifiers and metadata, plus an explicit mailmap/author callback for the personal email. Do not include the replacement map in the public repository.
3. **Decide the scope.** Rewrite `main` and recreate tags; remove/replace the public remote origin only after coordination; audit auxiliary Codex/harness tree refs and unreachable objects. Decide whether historical commit messages also need sanitization.
4. **Validate the rewritten repository.** Run a mirror verification (as below), all test suites, link checks, a fresh clone, and a review of the diff relative to the current sanitized tree. Verify the original private values are absent from all rewritten commits/refs and from the object database.
5. **Review impact before publishing.** All commit IDs change; open PRs, forks, download/release links, tag references, citations, collaborator clones and GitHub caches/object references are affected. Coordinate with collaborators, announce a reclone requirement, consider GitHub support for removing cached objects, and do not assume a force-push erases cached/old objects immediately.
6. **Push only with new explicit approval.** Force-push main and recreated tags, verify the remote, and keep the backup until the owner accepts the result. Do not change visibility or create releases without separate approval.

## Disposable mirror test

The assessment was tested in an isolated mirror under `/tmp`; the original repository was not modified.

- A mirror clone was created from the baseline refs; the two local non-commit Codex refs were removed from the mirror only. A temporary filtered-history rewrite was applied with a replacement map plus a commit author/committer callback, using temporary `git filter-repo` via `uvx`. The replacement map is outside the repository and is not reproduced here.
- Result: **42 commits** remain; all 42 commit IDs changed under the email rewrite; 332 tracked paths are identical; subjects/order/names/dates are preserved. `main` and tags `chapter-01`–`chapter-06`/`chapter-08` were recreated. All author and committer emails use the generic test identity. The mirror final commit is `0622bc13ccf5a19bd8eb7416c87f59046b103d67`; it is not the original history.
- Full-history post-filter scan of the mirror: private collection name **0**, identifiers **0**, source paths **0**, metadata **0**, machine paths **0**, unique private queries **0**, legacy fingerprint **0**, old email **0**. Two query strings that are also authored public synthetic dataset queries remain only in public benchmark/example contexts; this is the same public-data overlap recorded in [verification results](PHASE-16A-VERIFICATION-RESULTS.md).
- The mirror's commit author/committer email was replaced with a generic placeholder. The original personal email remains in the original history (P3).
- The mirror filter removed the origin remote and auxiliary tree refs; tag refs point to recreated commits. The mirror is disposable and was not pushed.
- Mirror limitations: this was a local test, not a GitHub object-cache/PR/remote verification; it did not audit binary assets, commit notes, issues/PRs/wiki, CI/package artifacts or external copies; no full application regression was run in the mirror. The mirror used committed HEAD only, not the uncommitted current-tree sanitization. The original public history and GitHub caches remain. Some non-literal business-specific descriptions require an owner risk decision even after literal replacement.

## Current-tree follow-ups identified by the assessment

The assessment snapshot identified a short private source-tree revision and a legacy 64-bit source fingerprint in private benchmark artifacts; these were resolved in the final current tree (redacted). `benchmarks/chapter-12-raw/regression-phase11.json` initially had public-query text replaced with anonymous labels; it was restored from the public regression because the public synthetic query text is not private data. The final current-tree verification records the resolution.

## Owner decisions

1. Authorize or decline filtered-history remediation and, if authorized, the exact replacement/mailmap scope and force-push plan.
2. Decide whether **P3** personal commit metadata is acceptable or must be rewritten.
3. Coordinate the impact on collaborators, existing clones, tags, forks, GitHub caches and the already-public remote.
4. Explicitly authorize any force-push/remote change; none was performed.
5. If history is not rewritten, explicitly accept that the current tree is sanitized while historical exposure remains.

## Conclusion

The current tree passes the current-tree privacy verification. **The historical disclosure is not resolved**: the original 42-commit public history and its remote/cached copies still contain the identified categories. The mirror demonstrates that a filtered rewrite is technically feasible and that the identified literals can be removed, but it is a proposed procedure requiring product-owner authorization, backups and coordinated force-push. No original history, branch, tag, remote or visibility was changed by Phase 16A.
