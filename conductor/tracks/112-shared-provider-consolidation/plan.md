# Shared provider consolidation plan

## 1. Reconcile existing work

- [x] Identify existing neutral crate, producer migration packet and distinct
  consumers; record current source and the older passport reference.
- [x] Compare full merge, shared dependency, keep separate and adapter-only
  retirement; select bounded consumer qualification.
- [ ] Confirm producer/current PR owners and reserve a disjoint provider slice.
- [ ] Inventory actual Sourceright callers, provider settings, supported hosts
  and release channels. Leave inaccessible consumers unknown.
- [ ] Pass documentation checks and independent review for this candidate.

## 2. Qualify one provider before changing defaults

- [ ] Select the smallest supported public provider already covered by the
  producer parity packet; no credentials or live calls in default tests.
- [ ] Reuse producer fixtures and add Sourceright's actual old/new adapter run.
  Confirm responses, errors, cache/retry policy and receipts independently.
- [ ] Keep legacy behavior behind the existing compatibility design; pin the
  candidate source explicitly without promoting unrelated schema/core changes.
- [ ] Exercise CLI outputs/exit codes and each corresponding GUI action with
  identical fixtures, including literal arguments, cancellation and refusal.
- [ ] Run producer and consumer native suites and independent review at exact
  heads. A source-only fixture proof cannot switch the consumer default.

## 3. Cut over and remove only the proven duplicate

- [ ] Test a disposable consumer's old-to-new migration and restoration of its
  old dependency/configuration. Retain parity receipts and provenance on rollback.
- [ ] Assign producer versus consumer CI, release and security ownership and
  verify receiving checks rather than copying a nested workflow directory.
- [ ] Switch one qualified adapter, observe actual receiving behavior, then
  delete only its duplicate implementation after all consumers are accounted for.
- [ ] Repeat only where measured maintenance savings exceed packaging, release
  coupling and regression cost. Retain distinct product models and releases.

## Candidate validation

This change contains Conductor Markdown and JSON only. The execution environment
is unavailable, so Cargo checks and repository scripts have not run on this
candidate. JSON/text/readback checks and independent source review can be recorded;
native and hosted checks remain open. No runtime behavior is claimed to have
changed. Revert the documentation commit to roll back this increment.
