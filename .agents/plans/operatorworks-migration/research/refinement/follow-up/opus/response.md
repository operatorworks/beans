# Fresh independent review: corrected operatorworks migration plan

Two material findings remain. Everything else I checked is consistent with the supplied source and request:

- **Serializer contract.** Six keys, progress suppressed in JSON mode, `latest` equals `release.tag`, and `update_available=false` is valid for a same-version forced pin. All match `src/cli/upgrade.rs:34-45` and `src/upgrade/mod.rs:83-112`.
- **Makefile `VERSION` → `BN_VERSION` override.** Makefile:5-7 supports it.
- **Strict manifest equality.** Preserved (`manifest.rs:78`, `install.sh:134`).
- **Fixture provenance.** Original values preserved, a generic note added, and no claim of untouched oracle bytes.
- **Guard.** Exempts only historical plans, and no docs require literal old paths.
- **Commit gates.** Scope, privacy and branch checks are all present.

## Finding 1: Targeted upgrade tests run under an embedded version that CI never uses

**Evidence**
- Package 2's "Commands and gates" runs both `cargo test --locked --lib upgrade` and `cargo test --locked --test native_cli upgrade` with `BN_VERSION=v0.5.1`.
- The same package says: "Do not make normal `cargo test` or reusable CI depend on an explicitly injected BN_VERSION."
- Package 1 runs its targeted test without injection, so the plan is internally inconsistent.
- In CI, `.github/workflows/ci.yml:26` uses a plain `actions/checkout@v7` with no `fetch-depth` or tag fetch. Native tests run through `make verify`.
- Makefile:5-7 exports `BN_VERSION` from `git describe --tags --match 'v*' --always --dirty`. On a shallow, tagless checkout that yields a bare abbreviated SHA, which is an incomparable version.
- Locally, `make ci` yields something like `v0.5.0-N-g<sha>`, a comparable development version (see `current_and_development_builds_stay_in_place`, mod.rs:232).

So the native CLI tests run under three different embedded-version regimes: injected `v0.5.1`, local describe output, and a CI SHA.

**Failure mode**
- A new native assertion could accidentally depend on the embedded version being comparable. Examples: `update_available` on a check before the pinned replacement, or `current` equality in the JSON.
- That test would pass in the prescribed local gate with `v0.5.1`, then fail or behave differently in CI's `make verify` under a bare SHA.
- The reverse can also happen. Either way, the local gate does not give the evidence the plan claims it does.
- The in-crate `Tree` tests are unaffected because `Request.current` is injected. The risk is the native journeys in item 2 and the curl-shim checks in item 3.

**Smallest correction**
- Drop `BN_VERSION=v0.5.1` from both Package 2 targeted commands.
- Add one sentence: native upgrade assertions must hold for any embedded version, including an incomparable bare SHA as produced by CI's shallow checkout. Run the native target once with `BN_VERSION` unset (or set to a SHA-like value) before relying on it.
- Keep `BN_VERSION=v0.5.1` only for the Cargo Git and `make install` installation rows, where the version banner is the thing being checked.

## Finding 2: The org-restriction attestation gate disagrees across documents

**Evidence**
- **07 acceptance checklist** (release line): "An organization owner attests effective restrictions where read access was denied, **or release remains blocked**."
- **03 settings audit:** "Op asks an organization owner to attest effective restrictions … an inherited restriction that prevents release must be resolved by Matt before tagging." This blocks only on a *known* restriction, not on missing attestation.
- **03 release checklist, steps 2 and 4:** step 2 says only "Check the effective settings above"; step 4's tag precondition is only Matt's version/SHA authorization. Neither mentions attestation.
- **06 risks table:** "unresolvable permissions block release". Again, this is not missing attestation.

**Failure mode**
- An executor following Package 3's step-by-step checklist, which is the operative procedure, can push the annotated tag with no attestation on record, because both org endpoints were denied.
- That satisfies Package 3 but fails the 07 acceptance criterion after an irreversible, outward-facing action. A published tag must never be moved, and the plan forbids recycling it.
- The reverse reading is also possible: 07 imposes a hard gate that the 06 risks table never surfaces as a blocking owner decision.

**Smallest correction**
Pick one rule and state it in all three places. Recommended:
- Add to 03 step 4: "Stop unless an organization owner's attestation of effective org rulesets/Actions restrictions is recorded (or org read access now succeeds and shows no blocking rule)."
- Add a matching row to 06 marked "blocking for release only".

If the attestation is not meant to be a hard gate, soften the 07 checklist wording instead. Either way, all three documents must agree before the tag step.
