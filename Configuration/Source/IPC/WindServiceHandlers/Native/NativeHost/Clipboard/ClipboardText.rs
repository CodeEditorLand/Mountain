//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardText: clipboard text helpers
//!
//! ## Contract
//!
//! - `Write(Arguments, Reason) -> Result<Value, String>`: writes argument 0 as
//!   clipboard text via `arboard` (using `""` when absent or not a string) and
//!   returns the `Store::Foundation::Discard::Ack::Fn` for `Reason`.
//! - `Read() -> Value`: the clipboard text as a JSON string, or `""` when the
//!   clipboard cannot be opened or holds no text.
//! - `MUST NOT` return `Err`; clipboard failures are ignored and the ack /
//!   empty string is returned (mechanism: `match` arms).
//!
//! ## Limits
//!
//! - Does not report whether a write succeeded; extra arguments are ignored.
//! - Cannot distinguish an empty clipboard from a read failure or a non-text
//!   payload; all answer `""`.
//!
//! Because: the text and find-text clipboard handlers repeated the same
//! `arboard` open/read/write body; one owner keeps the failure policy in step.

#[path = "ClipboardText/Write.rs"]
pub mod Write;

#[path = "ClipboardText/Read.rs"]
pub mod Read;
