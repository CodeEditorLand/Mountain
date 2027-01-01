//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG: encode and decode PNG clipboard images
//!
//! ## Contract
//!
//! - `Fn::Fn(<Width>, <Height>, <RGBA>) -> Vec<u8>`: encodes RGBA8 pixels as a
//!   PNG byte stream (signature, `IHDR` bit depth 8 / colour type 6, one `IDAT`
//!   of zlib-compressed unfiltered scanlines, `IEND`); zero width or height
//!   returns an empty vector.
//! - `Decode::Fn(<PNG>) -> Option<(usize, usize, Vec<u8>)>`: decodes an 8-bit
//!   non-interlaced grey, RGB or RGBA PNG into `(width, height, rgba)`.
//! - `MUST` pad rows missing from a short `RGBA` input with transparent black
//!   rather than truncating the PNG.
//! - Refuses an encoder write/finish failure by returning an empty vector and
//!   an unsupported or corrupt PNG by returning `None` (mechanism: empty `Vec`
//!   and `Option`).
//!
//! ## Limits
//!
//! - Does not verify PNG CRCs; `Decode` does not support palette, 16-bit or
//!   interlaced images and ignores chunk order beyond finding `IHDR` and
//!   concatenating `IDAT`.
//!
//! Because: `arboard` hands back raw RGBA8 and the workbench's `readImage`
//! expects PNG bytes; the workspace has no PNG crate.
//!
//! Implementation detail: `Chunk::Fn`, `Chunk_View::ClipboardPNGChunk_View`,
//! `Read_Chunks::Fn` and `Paeth::Fn` are private helpers used only by `Fn::Fn`
//! and `Decode::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "ClipboardPNG/Chunk.rs"]
pub mod Chunk;

#[path = "ClipboardPNG/Fn.rs"]
pub mod Fn;

#[path = "ClipboardPNG/Chunk_View.rs"]
pub mod Chunk_View;

#[path = "ClipboardPNG/Read_Chunks.rs"]
pub mod Read_Chunks;

#[path = "ClipboardPNG/Paeth.rs"]
pub mod Paeth;

#[path = "ClipboardPNG/Decode.rs"]
pub mod Decode;
