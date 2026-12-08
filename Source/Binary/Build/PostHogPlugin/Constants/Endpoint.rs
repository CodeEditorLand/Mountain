//! # PostHogPlugin::Constants::Endpoint: the OTLP collector endpoint
//!
//! ## What this is
//!
//! OTLP collector endpoint (`Pipe`). Default points at the local Jaeger
//! all-in-one HTTP receiver from `Land/Container/Compose.yaml`, and
//! `IPC::DevLog::EmitOTLPSpan` reads it instead of a hard-coded address.
//!
//! ## What it refuses
//!
//! A hard-coded collector: the address comes from the build, so a deployment
//! cannot silently ship the local default.

pub const Const:&str = env!("Pipe");
