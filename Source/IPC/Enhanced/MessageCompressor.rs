//! # Message Compressor and Batching
//!
//! Buffers IPC messages into batches, then compresses on
//! flush using Brotli / Gzip / Zlib at the configured level.
//! `Compressor::Struct` is the engine; the DTOs are split into
//! their own siblings.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod BatchConfig;

pub mod BatchStats;

pub mod CompressedBatch;

pub mod CompressionAlgorithm;

pub mod CompressionInfo;

pub mod CompressionLevel;

pub mod Compressor;
