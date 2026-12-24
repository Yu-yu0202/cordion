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

//! Outgoing REST request payloads.
//!
//! These types model the body documented for an endpoint. They implement
//! `serde::Serialize` and can be used to build JSON independently of the
//! client. Routes, query parameters, headers, and request execution are
//! separate from the body.
//!
//! # Choosing a body
//!
//! | Use case | Modules |
//! | - | - |
//! | Channels, threads, permissions, and invitations | [`channel`], [`invite`] |
//! | Messages, webhooks, and interaction responses | [`message`], [`webhook`], [`interaction`] |
//! | Guild management and members' voice states | [`guild`], [`auto_moderation`], [`voice`] |
//! | Applications and commands | [`application`], [`application_command`] |
//! | Users, emoji, and stickers | [`user`], [`emoji`], [`sticker`] |
//! | Entitlements and Discord Social SDK | [`monetization`], [`social`] |
//!
//! Look up the type for the endpoint and operation you are calling, even where
//! fields have the same name. For example, message creation and editing handle
//! unset fields differently. See [`crate::request`] for the endpoint methods
//! available on the client.
//!
//! # Borrowing fields and representing empty values
//!
//! Fields backed by [`Cow`](std::borrow::Cow) can borrow a `&str`, a slice, or
//! an existing model value. They can also take ownership of an input when you
//! need the payload to outlive the original borrow. Borrowing avoids copying
//! that input before serialization; JSON encoding still produces output bytes.
//!
//! Depending on the field, `None` omits the key. Fields using
//! [`Patch`](crate::patch::Patch) additionally distinguish an explicit `null`
//! from an omitted key: `Patch::Unchanged` omits the key, `Patch::Null` writes
//! `null`, and `Patch::Set` writes a value. An empty collection writes `[]` or
//! `{}` when explicitly supplied. These representations can have different
//! effects, such as preserving a value, clearing it, or replacing a list. Check
//! the field documentation before building an update payload.
//!
//! A serializable body is not necessarily accepted by Discord. Permissions,
//! required combinations of fields, and limits such as string lengths still
//! apply. Multipart file contents are supplied separately from their JSON
//! metadata; see [`crate::multipart`].
//!
//! # Examples
//!
//! ```
//! use cordion_http::patch::Patch;
//! use cordion_http::payload::{channel::VoiceStatusPayload, webhook::EditWebhookMessagePayload};
//! use serde_json::{json, to_value};
//!
//! # fn main() -> serde_json::Result<()> {
//! let text = String::from("The event has started");
//! let edit = EditWebhookMessagePayload {
//!     content: Patch::Set(text.as_str().into()),
//!     ..EditWebhookMessagePayload::default()
//! };
//! assert_eq!(to_value(edit)?, json!({"content": "The event has started"}));
//! assert_eq!(to_value(VoiceStatusPayload::default())?, json!({"status": null}));
//! assert_eq!(
//!     to_value(VoiceStatusPayload { status: Patch::Unchanged })?,
//!     json!({})
//! );
//! # Ok(())
//! # }
//! ```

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
pub mod social;
pub mod sticker;
pub mod user;
pub mod voice;
pub mod webhook;

#[cfg(test)]
mod tests;
