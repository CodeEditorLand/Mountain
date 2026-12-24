//! # LibraryMountain::Track::FrontendCommand: frontend command dispatcher
//!
//! ## Contract
//!
//! - Declares `DispatchFrontendCommand`: the Tauri command handler
//!   `DispatchFrontendCommand<R: Runtime>(AppHandle<R>,
//!   State<Arc<ApplicationRunTime>>, String, Value) -> Result<Value, String>`
//!   logs `Command`, creates the effect via `CreateEffectForRequest` and runs
//!   it with a cloned runtime.
//! - `MUST` keep the double-segment path
//!   `Track::FrontendCommand::DispatchFrontendCommand::DispatchFrontendCommand`:
//!   `tauri::generate_handler!` finds the `__cmd__DispatchFrontendCommand`
//!   companion beside the function, and the function name is the command wire
//!   name.
//! - Refuses a creation failure by logging it and returning `Err(String)`
//!   (mechanism: `match`/`Result`).
//! - Refuses an effect failure by propagating its `Err(String)` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not validate `Command` or `Argument` beyond effect creation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The `DispatchFrontendCommand` Tauri command handler.
pub mod DispatchFrontendCommand;
