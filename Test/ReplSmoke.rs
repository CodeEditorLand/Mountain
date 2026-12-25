//! # LibraryMountain::Test::ReplSmoke: DebugREPL loopback wire-contract smoke
//!
//! ## Contract
//!
//! - `Ping_Answers_Pong`: sends `ping` and asserts the exact reply `ok pong`.
//! - `State_Answers_Ok`: sends `state` and asserts an `ok ...` reply whose
//!   `pid=`, `uptime_ms=` and `watches=` tokens are numeric, `pid` is a
//!   positive process id, and the reply is a single line.
//! - `Unknown_Form_Is_Refused`: sends a form the REPL does not declare and
//!   asserts a `refused: ...` reply, then proves the connection still answers
//!   `ping` afterwards.
//! - `Pipelined_Lines_Answer_In_Order`: writes `ping`, `state`, `ping` in one
//!   write and asserts three replies come back in order (`ok pong`, `ok ...`
//!   state, `ok pong`).
//! - `Blank_Lines_Are_Ignored`: writes `ping`, an empty line, a whitespace
//!   line and `state` in one write and asserts exactly two replies, in order,
//!   then proves the stream is still in sync with a final `ping`.
//! - `Repl_Stays_Opt_In`: static gate over `Cargo.toml` and
//!   `Configuration/Source/Binary/Host.rs`: the `DebugREPL` feature is
//!   declared, is not part of `default`, and the host module is behind
//!   `#[cfg(feature = "DebugREPL")]`.
//! - `Repl_Binds_Loopback_Literal`: static gate over the DebugREPL source
//!   tree: the listener binds the `127.0.0.1` loopback literal.
//! - `MUST` skip (pass with a printed notice) when no REPL is listening on the
//!   loopback port, so the default `cargo test -p Mountain --test ReplSmoke`
//!   is green without a running app (mechanism: `Connect::Fn` returns `None`
//!   and every live test returns early). `LAND_REPL_REQUIRE=1` turns the skip
//!   into a failure for CI jobs that expect a live app.
//! - `MUST` fail when a live REPL answers a declared form wrongly, times out,
//!   closes the connection, or when a static gate is violated (mechanism:
//!   `assert!`/`assert_eq!`/`panic!` in `Test/Repl/**`).
//!
//! ## Wire contract (the part this target pins)
//!
//! - Transport: TCP on `127.0.0.1:<LAND_REPL_PORT|5051>`; the default matches
//!   Mountain's `DebugREPLPort` default. The listener is loopback-only and is
//!   compiled only with the `DebugREPL` Cargo feature and started only when
//!   `DebugREPL` is truthy (`1`, `on`, `true`, `yes`).
//! - Framing: one non-empty request line (LF or CRLF terminated) produces
//!   exactly one reply line; blank/whitespace-only lines produce no reply.
//!   Requests may be pipelined; replies come back in request order.
//! - Replies: `ok ...` is success (`ping` is exactly `ok pong`), `refused: ...`
//!   is a declared refusal (unknown form, unknown source). The connection
//!   stays open and usable after a refusal.
//! - Only the forms above are asserted here. The extended control forms
//!   (`call`, `alert`, `extensions`, `icons`, DTOs, `eval`, test bridge) are
//!   owned by the `DebugREPL` work and are specified in
//!   `land-app-testing/references/ms-test-repl-plan.md`; this target is the
//!   independent baseline that must keep passing while they are added.
//!
//! ## Running
//!
//! ```powershell
//! # No app needed: live tests skip, static gates run.
//! cargo test -p Mountain --test ReplSmoke
//!
//! # Against a running app (DebugREPL feature + runtime flag):
//! $env:DebugREPL = '1'; $env:DebugREPLPort = '5051'   # set before launching Mountain
//! $env:LAND_REPL_PORT = '5051'
//! cargo test -p Mountain --test ReplSmoke -- --nocapture
//! ```
//!
//! ## Limits
//!
//! - Black-box TCP client only: it does not link `LibraryMountain`, does not
//!   start, stop or signal Mountain, and never requires CDP or a WebView.
//! - It cannot enable the REPL from outside; a build without the `DebugREPL`
//!   feature and `DebugREPL=1` at launch has nothing to connect to, so the
//!   live tests skip.
//! - One connection per test, each with its own read timeout
//!   (`LAND_REPL_TIMEOUT_MS`, default 5000 ms); a connected peer that never
//!   answers `ping` is a failure, not a skip.
//! - The static gates read source text (comments count); they do not parse
//!   Rust or TOML beyond the `[features]` table's `default` list.
//! - Extended forms and upstream VS Code test execution are not exercised
//!   here; see the plan reference for the MVP-1 bridge target.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Repl/Support.rs"]
mod Support;

#[path = "Repl/Smoke.rs"]
mod Smoke;

#[path = "Repl/Contract.rs"]
mod Contract;
