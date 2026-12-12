# Historical JSONL fixture versus recurrence guard

Discovered during the final broad guard audit after the reviewed source snapshot. No source fixture was modified.

The user asked to ignore JSONL fixtures in the initial reference inventory, and also requested a recurrence guard exempting only historical .agents/plans. A complete tracked-file search finds nine exact retired-repository references in seven records of `tests/fixtures/native-baseline/cmd/bn/testdata/beans_export_2026-09-10.jsonl`: lines 28 (two), 37, 39, 80, 83 (two), 86 and 172. They occur in historical description, close_reason and notes fields.

`tests/fixtures/native-baseline/provenance.json` records the original authored-file SHA-256 for this fixture. `tests/fixtures/native-baseline/README.md` identifies these as static inputs with original provenance. `docs/verification.md:6–8` says independently authored semantic tests and byte preservation justify changes rather than blind expected-output regeneration. `tests/native/commands.rs:799–853` imports this fixture and verifies force reimport makes no change and no rejected issues.

The current only-plans-exempt guard will therefore fail before any regression occurs. This cannot be silently solved by exempting the fixture (changes the stated guard scope), rewriting preserved historical input (requires explicit policy choice), or hiding the literal behind JSON escaping (evades the policy).

Matt was asked to select one concrete policy: (1) retarget these nine fixture references mechanically and update affected provenance/test expectations without changing unrelated input; or (2) retain the fixture unchanged and explicitly exempt it from the guard. The first preserves the requested guard scope. The second preserves historical fixture bytes but changes the guard scope. No answer has been assumed.

Until resolved, implementation readiness is Blocked for package 1's guard/fixture boundary. All release authorization gates and unrelated work packages remain unchanged. After an answer, amend the affected work packages and refresh panel evidence as required by the implementation-plan skill; do not call this snapshot Ready while the policies conflict.

## Recovery after the answer

Record Matt's explicit choice in this file; amend 00/01/06/07 and research/brief.md/decision.md. If the choice changes the guard hard constraint, regenerate all three proposals and reopen selection; otherwise refresh the affected evidence and review boundary. Use fresh output directories, preserve the prior artifacts and follow the skill's three-seat refinement rules. For the installed helper, set IMPLEMENTATION_PLAN_SKILL_DIR to its local installation, prepend the compatible Cursor CLI and `$HOME/.local/bin` to PATH, and run `env -u CLAUDE_CODE_OAUTH_TOKEN python3 "$IMPLEMENTATION_PLAN_SKILL_DIR/scripts/panel.py" doctor`; then its `run --prompt <refreshed-packet> --out <new-research-directory>` for all seats. Only mark Ready after the policy is explicit and all required reviews/dispositions close. This authorizes no implementation, PR or release.
