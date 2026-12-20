```rust
// # Surface::EditorModel: the derived Editor model
//
// ## Contract
//
// - Lowers the `Editor` plan from `Knowledge.redb` (`Land.BehaviouralIR/0`)
//   into ordinary Rust types and functions.
// - `MUST NOT` be edited by hand: `Build` regenerates the file from
//   `Knowledge.redb` (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build` run; an absent or foreign plan fails
//   the build.
// - Members without a native counterpart are listed in `UNSUPPORTED` instead
//   of being emitted.
//
```
