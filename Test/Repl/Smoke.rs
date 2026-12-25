//! # LibraryMountain::Test::ReplSmoke::Smoke: live loopback wire-contract tests
//!
//! Each child owns one test. Every test connects on its own and skips with a
//! printed notice when no REPL is listening (see `Support::Connect`).

#[path = "Smoke/Ping_Answers_Pong.rs"]
pub mod Ping_Answers_Pong;

#[path = "Smoke/State_Answers_Ok.rs"]
pub mod State_Answers_Ok;

#[path = "Smoke/Unknown_Form_Is_Refused.rs"]
pub mod Unknown_Form_Is_Refused;

#[path = "Smoke/Pipelined_Lines_Answer_In_Order.rs"]
pub mod Pipelined_Lines_Answer_In_Order;

#[path = "Smoke/Blank_Lines_Are_Ignored.rs"]
pub mod Blank_Lines_Are_Ignored;
