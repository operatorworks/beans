# Design selection

Hard gates are the admission rules, confidential credential delivery, authenticated browser subresources and zero rejected writes in the brief. Score each proposal from 0 to 2 for complete coverage, minimal credential exposure, fit to existing browser clients, and reproducible defensive verification. Break ties by the fewest new stateful components.

## Selection at the unchanged base

Scores in rubric order (coverage, exposure, browser fit, verification; maximum 2 per column).

| Seat and proposal | Scores | Disposition |
|---|---|---|
| Opus initial | 1 / 0 / 2 / 2 | Cookie bootstrap preserves native subresources. Printing the fragment on stderr fails redirected-log confidentiality. |
| Sol initial | 2 / 1 / 2 / 2 | Best launch delivery. A host-scoped session cookie also travels to other ports. Adopt private terminal/file delivery. |
| Grok initial | Hard gate failed | A public document GET issues the credential. Possession of the launch URL would cease to distinguish authorized clients. Retain decoded classification and bodyless method coverage. |
| Opus cookie-free pass | 2 / 1 / 2 / 2 | Selected browser and admission base. Fits the public embedded bundle and identifies both protected browser transports. Correct launch output, fixed-width comparison and SVG treatment. |
| Sol cookie-free pass | 2 / 2 / 1 / 2 | Sound private launch handoff and header transport, but fetching a second protected JS/CSS bundle adds complexity for public compiled code. |

Opus and Sol converged on credentialed cookies in pass one, then on header-only transport in the bounded divergence pass. Their launch and public bundle choices differ. The selected design combines the simpler public shell with Sol's private launch handoff. Prefer a library comparison over a hand-rolled loop. No ambient credentials, iframe bridge, new persistent session table or URL tickets. Browser code now owns stream reconnection and authenticated image hydration; test both on a full embedded build.
