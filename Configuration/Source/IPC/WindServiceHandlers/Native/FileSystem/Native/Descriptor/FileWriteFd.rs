//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd: `Fn::Fn(Arguments) -> Result<Value, String>`: writes a byte range of
//!
//! ## Contract
//!
//! - `Fn::Fn(Arguments) -> Result<Value, String>`: writes a byte range of
//!   `Arguments[2]` at offset `Arguments[1]` to fd `Arguments[0]`, using
//!   `Arguments[3]` as the data offset and `Arguments[4]` as the length, then
//!   flushes and returns the bytes written.
//! - `MUST` accept a bare number array, `{buffer}`/`{data}` wrappers
//!   (recursively), or a stringified index map as the data argument (mechanism:
//!   `ExtractBytes::Fn`).
//! - `MUST` remove the file from `GetFdTable().Files` for the write and
//!   reinsert it before returning, including on seek/write/flush error
//!   (mechanism: `remove` + unconditional `insert`).
//! - Refuses a data argument `ExtractBytes::Fn` cannot decode, fd `0`, unknown
//!   fds and seek/write/flush failures with formatted `Err(String)` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - No length cap: the slice is bounded by the extracted byte vector.
//! - Writes beyond the extracted data are clipped to its length.
//!
//! Implementation detail: `ExtractBytes::Fn` is used only by `Fn::Fn`.
//! Test harness: `Test` holds the unit cases for `ExtractBytes::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ExtractBytes;

pub mod Fn;

#[cfg(test)]
mod Test;
