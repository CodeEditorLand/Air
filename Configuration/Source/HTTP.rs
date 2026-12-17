//! # Air::HTTP: secured HTTP clients with DNS override
//!
//! ## What this is
//!
//! The module interface for Air's HTTP clients; it declares the `Client`
//! child and holds no definition of its own. Clients resolve through the
//! local DNS server so `*.editor.land` resolves only to `127.x.x.x`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `HTTP::Client` owns
//!   client construction and DNS-override enforcement.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Client;
