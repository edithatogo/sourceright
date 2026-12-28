# Merge-conflict observer adoption — 2 December 2026

## Historical task scope (2–17 December 2026)

This Track 89 maintenance task adds the read-only observer caller, adapts
`scripts/check-workflow-harness.ps1` to its single reviewed reusable job and
retains the exact shared source in
`merge-conflict-reconcile-source-20261202.json`. This is the complete source
scope with this record. Existing Track 89 plan ownership, other workflows and
provider-consolidation tasks are unchanged. The exact harness path and new
caller have no overlap with the complete 40-PR file inventory; every current
PR head and the default ref were rechecked before editing.

Base commit: `37ea1af4740feecdaff7fb92fc428fde9f91a324`.
Actual base tree: `24ce7762a11a0be69c0c9d81dc0c83504874bf5b`.
No local commit or remote mutation was made during preparation.

## Source and authority

Both the reusable-workflow reference and checked-out central source select
`815472862ddc38564816363f1d7d98a9a83306dd` in repository-standards.
The selected central implementation source is
`521a9fdce31ffec7995f66caf545c18e4e472024`.
The [exact shared workflow](https://github.com/edithatogo/repository-standards/blob/815472862ddc38564816363f1d7d98a9a83306dd/.github/workflows/reusable-merge-conflict-reconcile.yml)
has Git blob `8f05c4e0f48445c1c45da0027a9f3541a2dd49f2` and SHA-256
`6d88a693cd681cbe03b426679deb68c1b780948c87e8467931eca636a46c90a4`.
The retained source contract contains the original provider-returned bytes.

The caller grants only contents-read and pull-requests-read permissions and
passes no inherited secrets. It checks out no PR code. PR events, main pushes,
workflow notifications, manual invocation and the daily fallback wake a
serialized read-only observer; its own workflow notifications are excluded.
The shared job checks out only immutable central source with persisted
credentials disabled, has a 12-minute timeout and prepares at most two bounded
proposals. Observations and candidate evidence are stored as workflow artifacts.

No remote branch update, automatic merge, model call, source-rights decision or
publication authority is introduced. Existing release, security, robustness,
coverage and mutation gates retain their scope.

## Bounded reusable-job policy

GitHub does not allow a caller job to add `timeout-minutes` beside `uses`.
The old harness therefore rejected this valid caller because it could not see
the timeout in the called job. The native RED run reproduced that one failure.

The compatibility path accepts only this exact reviewed caller, including its
source input, permissions, concurrency and absence of local steps or secrets:
SHA-256 `dd7a3c925314a5f9ad4f33601e1b7963678e1dd56d84819a61847c69418ae530`.
It reads a bounded regular source-contract file, checks the exact repository,
revision, path, Git blob and expected SHA-256, verifies the retained source bytes
and derives the actual 12-minute bound. There is no network fetch or code
execution from that evidence file. A changed caller or source contract fails.
Unrecognized job-level reusable references remain failures even if they carry
a misleading inline timeout. Ordinary job timeout, immutable action and
checkout-credential rules remain required.

## Native validation

PowerShell 7.7.0 was obtained from the official GitHub release, with its original
76,881,682-byte archive verified against provider SHA-256
`c89d9c682d2c403dfe726f3df948e359675235a5bd6fab535776de69729ca0cb`.
It was extracted into a private temporary tool directory; no system runtime or
repository dependency was changed.

`pwsh -NoProfile -NonInteractive -File scripts/check-workflow-harness.ps1`
passes all 23 current workflows. The native regression exercise passes 28
cases: the complete repository harness, the approved caller, an ordinary local
job and 25 expected refusal controls. Those controls cover mutable and unknown
pins, mismatched inputs, write scopes, inherited secrets, local execution,
misleading caller timeouts, altered source bounds and checkout, source revision
or digest changes, missing source evidence and the existing ordinary-job gates.

Cargo and the complete native release/coverage/robustness matrix were not run in
this environment. The focused policy evidence does not replace those gates or
claim hosted qualification. The receiving PR must pass the selected central
qualification and applicable consumer checks on its actual source and tested
merge before normal protected integration and main readback.

## Rollback

Remove the observer, source contract and this record and revert only the scoped
harness compatibility change. Existing workflow files, Track 89 plan entries,
dependency locks and release settings need no reset.

## Current integration — 20 December 2026

Main commit `99fcb7d11e3191fbc921dfa125126ccf8731ce07` already includes
PR #185's observer. This continuation preserves that caller byte for byte,
including its restricted completed-workflow triggers and central revision
`3723466f0686592669a08f1d5f0df8f0b5e0cfa0`. The historical results above describe the earlier candidate.

The retained observer-specific proof now uses
`merge-conflict-reconcile-source-20261220.json`. The current caller SHA-256 is
`fc35a5ee36eadad6985577be4bb938e6ac91ebe1ee46763aa1ef5c8a5ad212fb`; the central workflow Git blob is
`d63877df190fcf1fc0ab3e91d91c70144d552582` and its SHA-256 is
`742ec8df3eca6ccb9685eab3995240d61cd003f0597d277c05e56e9ebff90653`. The checked source keeps a 12-minute timeout.
The older source contract remains historical evidence.

Current main's general support for job-level reusable workflows remains in
place. Only the named observer must match its exact retained caller and source
contract. Ordinary job timeouts, SHA pins and checkout credentials are checked
as before. The existing Quality job also runs native regression cases for
the observer proof and the ordinary workflow rules.

Native PowerShell 7.7.0 passes the complete 23-workflow harness and all 30
regression cases on Linux. The cases cover both valid callers, changed caller
authority and triggers, missing or altered source evidence, symbolic links,
size bounds, ordinary job timeouts, action pins and checkout credentials.
`git diff --check` passes. Hosted required checks and receiving-main readback
remain integration gates; these focused checks do not qualify the Rust matrix.

To roll back this continuation, revert only the observer-specific proof,
20 December contract and added regression step. Preserve PR #185's deployed
caller and current main's general reusable-workflow support. The earlier
rollback section applies only to the historical adoption candidate.

## Cache access and manual maintenance on 28 December 2026

The observer now limits cache access to reads. Its updated caller SHA-256 is
`3cce4da15da54ac26b6dc48f7d3df297d8e47e0415c2d11d676478b3e9417a71`.
The source, triggers, permissions and 12-minute timeout are unchanged.
The workflow harness rejects the previous digest, a missing cache limit and
write access. Quality uses actionlint 1.17.1 to check this syntax.

For a maintenance proposal, the repository owner can run **Local agent
maintenance** on the default branch. The caller pins the workflow and
tools to `06cbb4d763719f0ef00ea22b519c9f496482b8de`. It uses a local model
on a standard public Linux runner. The workflow harness and its regression
tests run before and after the proposed change.

Review the preview and checks first. To request a new candidate branch,
set `dry_run` to false and `allow_write_branch` to true. Inspect that new
diff before opening a pull request. The workflow cannot approve or merge it.
The maintainer still reviews changes under the harness track.
