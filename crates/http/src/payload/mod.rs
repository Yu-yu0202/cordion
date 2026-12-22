/*
 * SPDX-License-Identifier: MPL-2.0
 *
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the Mozilla Public License,
 * v. 2.0. If a copy of the MPL was not distributed with this file, You can
 * obtain one at https://mozilla.org/MPL/2.0/.
 */

//! Outgoing REST request payloads.
//!
//! Payloads serialize with Serde. Fields backed by [`Cow`](std::borrow::Cow)
//! can borrow strings, slices, and resources or own them when needed.
//! See [`crate::request`] for available endpoint methods.

pub mod application;
pub mod application_command;
pub mod auto_moderation;
pub mod channel;
pub mod emoji;
pub mod guild;
pub mod interaction;
pub mod invite;
pub mod message;
pub mod monetization;
pub mod sticker;
pub mod user;
pub mod voice;
pub mod webhook;

#[cfg(test)]
mod tests;
