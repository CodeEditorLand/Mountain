```rust
// # Surface::TrackModel: the derived Track model
//
// ## Contract
//
// - Derives `Order`, `Declining`, `Predicate`, `Provider`, `Finding`,
//   `Realization` and `Delegate` from the dispatcher's own source.
// - `MUST NOT` be edited by hand: `Build` regenerates the file from the
//   source tree (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build` run; an absent dispatcher or empty
//   dispatch sequence fails the build.
// - Assumes the provider type and predicate enum resolve at its include site.
//
```
