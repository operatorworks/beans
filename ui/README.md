# bn UI

Svelte 5 + Vite app embedded into the `bn` binary by Rust `build.rs`. The app provides the
issues board and wiki over the native HTTP API.

## Development

```sh
npm ci
npm run dev
```

For live backend testing, run `make release-build` at the repository root, start `bin/bn serve` and open its private launch URL. This serves the bundle and API from the same origin.

## Checks

```sh
npm run test
npm run check
npm run build     # writes dist/, embedded by the next Cargo build
```
