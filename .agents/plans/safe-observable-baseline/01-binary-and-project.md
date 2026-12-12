# Binary identity and project selection

Build a proposed `bn capabilities` entry point from the running binary. Dispatch it before update checks, configuration lookup and hub validation in src/lib.rs and src/cli/commands.rs. Report BN_VERSION, supported output contracts, embedded UI kind and sorted canonical user-invocable command paths. Reuse the built Clap tree behind src/cli/manual.rs. Generate the command table in docs/cli.md from the same walk and verify a byte-for-byte regeneration. Exercise nested channel verbs and root commands with operands.

Have build.rs identify the committed placeholder by its bytes and verify the full build contains its referenced entry assets. Report placeholder, full or incomplete from the embedded bytes. Expose the same build facts in version details and health. Compare against the actual HTTP root and fetch a referenced asset from the full build. Use the canonical distribution identity merged by the PR 28 owner. Never infer it from the local checkout's origin.

At the serve dispatch before server::run, use vault::resolve with read semantics and the same flag, environment and Git context as CLI status. Pass the result into App construction. Preserve the hub-wide view outside a linked project. Report ambiguous or invalid explicit projects consistently and start no writer on failure. Compare health and CLI result from two linked repos with conflicting flag/environment inputs, a missing explicit project, an unlinked cwd and an absent hub.

Pass the selected project through the existing String argument. Use the existing empty project representation for hub-wide view and report an unrepresentable name as a diagnostic. Keep canonical release identity qualification in package 04.
