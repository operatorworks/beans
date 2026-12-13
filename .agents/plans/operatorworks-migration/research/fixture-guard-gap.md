# Historical JSONL fixture policy: resolved

Decision: preserve `tests/fixtures/native-baseline/cmd/bn/testdata/beans_export_2026-09-10.jsonl` byte-for-byte and exempt only that exact fixture path from the recurrence guard, alongside `.agents/plans/**`. Put a comment beside the exclusion explaining immutable historical issue data and its provenance SHA-256. All other tracked product content, including sibling JSONL files, remains subject to the strict case-insensitive old-path guard. This is the planner's decision under Matt's follow-up instruction; Matt can override it. It introduces no runtime redirect, bridge, compatibility code or flag.

## Source evidence rechecked for this follow-up

The export's actual SHA-256 is `8cbbe31c98e116007f4fe357023e5c1e14c4f439d873b8a789fee1be54bf2a39`, exactly matching its entry in `tests/fixtures/native-baseline/provenance.json`. That metadata records original source commit `718726a580c19becd5fb57513be9e76fda40ea26`. The fixture README identifies static authored inputs and original byte hashes, not generated current release configuration.

A case-insensitive JSON-field inventory finds nine occurrences of `mattsp1290/beans` in seven historical issue records. They are prose repository-path mentions in descriptions, closure reasons and notes, not executable release defaults, remote configuration or test URL parameters:

| Export line | Issue | Field | Occurrences |
| --- | --- | --- | --- |
| 28 | bean-counter-4q7 | description | 1 |
| 28 | bean-counter-4q7 | close_reason | 1 |
| 37 | bean-counter-6cq | notes | 1 |
| 39 | bean-counter-67k | description | 1 |
| 80 | beans-f06 | close_reason | 1 |
| 83 | beans-vm4 | description | 2 |
| 86 | beans-jt7 | description | 1 |
| 172 | beans-vgn | description | 1 |

`tests/native/commands.rs::native_live_bd_export_force_rerun_is_no_change_and_no_hub_errors` reads this file from disk, imports it into a disposable hub, requires more than ten imported issues and no rejected issues, then force-imports it again and asserts no rejected issues and unchanged hub HEAD. There is no fixed imported HEAD hash or byte-for-byte expected CLI output for this case. Repository searches for the export name and provenance metadata found no executable consumer enforcing this provenance digest. This does not make rewriting authored data desirable: replacement changes fixture bytes, the recorded digest ceases to describe them, and imported issue bodies/history change even if the semantic import/idempotence assertions still pass. Retargeting is therefore not a provenance-preserving simplification.

Keep this separate from `tests/fixtures/expected/config-codec.json`: package 1 still mechanically retargets current config examples there and preserves its original metadata with a documented substitution note. That fixture is not exempt.

## Guard and readiness consequences

Package 1 specifies the exact-path exclusion and adjacent comment, passing tests for that path and historical plans, and failing tests for sibling/other JSONL paths, mixed-case URLs, active docs and command errors. Verify the original export digest during implementation review. Do not exempt a directory, hide paths through escaping or broaden allowances.

The initial audit skipped JSONL by instruction; the later full audit exposed the mismatch. This follow-up resolves it explicitly. Status: Ready for implementation. The user explicitly requests one quick consistency self-review and no full panel for this amendment. Historical panel packets remain unchanged and are not presented as approval of these new decisions. Release/version authorization remains a separate gate; no implementation, test imports or hub writes occurred during this planning follow-up.
