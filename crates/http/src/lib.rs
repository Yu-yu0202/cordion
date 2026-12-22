/*
 * SPDX-License-Identifier: MPL-2.0
 *
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

//! Discord HTTP API transport and request support.
//!
//! This crate owns the HTTP-facing side of communication with Discord: using
//! Discord's wire data, handling request and response payloads, and applying
//! HTTP-level behavior defined by the API. [`cordion_model`] supplies the
//! resource types carried across that boundary.
//!
//! # Scope
//!
//! The HTTP API has different concerns from the [`cordion_model`] crate:
//!
//! - Discord's wire payloads remain in [`cordion_model`]; this crate is
//!   responsible for transporting those payloads.
//! - HTTP semantics such as status handling, response parsing, and request
//!   configuration stay behind this crate's HTTP-facing boundary.
//! - Gateway events and persistent application state do not belong here.
//!
//! # Protocol conventions
//!
//! HTTP interactions follow Discord's documented API behavior. Payload
//! representations, identifiers, and validation rules are defined by the API
//! contract rather than inferred from internal application state.
//!
//! Network failures and protocol errors are distinct outcomes: a successfully
//! received response and an operation that could not be sent or decoded must
//! not be represented in the same way. Discord may also add fields or values
//! to payloads, so HTTP decoding does not unnecessarily reject forward-compatible
//! protocol data.
//!
//! See [Discord's API documentation](https://docs.discord.com/developers) for
//! the authoritative endpoint definitions and behavior.

pub mod client;
pub mod multipart;
pub mod payload;
pub mod rate_limiter;
mod route;
