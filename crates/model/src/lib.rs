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

//! Wire-format models for Discord API resources.
//!
//! Use these models to read Discord resources, endpoint responses, and
//! events without creating a client. The models follow Discord's wire shapes;
//! applications own their caches and normalized state separately. Check the
//! field documentation to see whether missing and `null` values are treated
//! alike and how `None` is serialized.
//!
//! # Examples
//!
//! ```
//! use cordion_model::channel::{Channel, ChannelId, ChannelType};
//!
//! # fn main() -> serde_json::Result<()> {
//! let channel: Channel = serde_json::from_str(
//!     r#"{"id":"1099032703076216842","type":0,"name":"general"}"#,
//! )?;
//! assert_eq!(channel.id, ChannelId::new(1_099_032_703_076_216_842));
//! assert_eq!(channel.kind, ChannelType::GUILD_TEXT);
//! assert_eq!(channel.name.as_deref(), Some("general"));
//! # Ok(())
//! # }
//! ```
//!
//! # Wire conventions
//!
//! - Snowflakes are decimal strings in JSON and [`id::Id`] values in Rust.
//! - Permission bitfields are decimal strings in JSON and
//!   [`permission::Permission`] values in Rust. Unknown bits are preserved.
//! - Timestamps are ISO 8601 strings exposed as [`std::time::SystemTime`].
//! - Values Discord may extend, such as enum-like integers and bitfields, keep
//!   the unrecognized value instead of failing to decode.
//! - Response payloads whose shape differs from a resource object are modeled
//!   in the owning resource's module. Outgoing REST request bodies live in
//!   `cordion_http::payload`.
//!
//! # Module map
//!
//! Resources Discord documents as objects live in the module named after that
//! resource. Related objects, partial variants, flags, and response payloads
//! live in submodules and are re-exported at the resource module root, so
//! `cordion_model::<resource>::Type` is the path to remember.
//!
//! | Category | Modules | Contents |
//! | - | - | - |
//! | Core resources | [`user`], [`guild`], [`channel`], [`role`], [`emoji`], [`sticker`], [`message`], [`component`], [`interaction`], [`voice`], [`invite`], [`webhook`] | The resources most applications work with |
//! | Application resources | [`application`], [`application_command`], [`auto_moderation`], [`audit_log`] | Application configuration, its commands, moderation, and audit data |
//! | Events | [`event`] | Gateway payloads ([`event::gateway`]), HTTP event payloads ([`event::webhook_event`]), and presence and activity data ([`event::presence`]) |
//! | Monetization | [`monetization`] | [`monetization::sku`], [`monetization::subscription`], and [`monetization::entitlement`] |
//! | Social SDK | [`social`] | [`social::lobby`] and [`social::identity_profile`], used only by Discord Social SDK integrations |
//! | HTTP and authorization | [`http`], [`oauth2`] | HTTP error bodies, rate-limit responses, and `OAuth2` resources |
//! | Cross-cutting | [`id`], [`permission`], [`timestamp`] | IDs, permissions, and Discord timestamp serialization |
//!
//! [`user`]: user
//! [`guild`]: guild
//! [`channel`]: channel
//! [`role`]: role
//! [`emoji`]: emoji
//! [`sticker`]: sticker
//! [`message`]: message
//! [`component`]: component
//! [`interaction`]: interaction
//! [`voice`]: voice
//! [`invite`]: invite
//! [`webhook`]: webhook
//! [`application`]: application
//! [`application_command`]: application_command
//! [`auto_moderation`]: auto_moderation
//! [`audit_log`]: audit_log
//! [`event`]: event
//! [`monetization`]: monetization
//! [`social`]: social
//! [`id`]: id
//! [`permission`]: permission
//!
//! See [Discord's API documentation](https://docs.discord.com/developers) for
//! the authoritative resource definitions.

extern crate self as cordion_model;

pub mod application;
pub mod application_command;
pub mod audit_log;
pub mod auto_moderation;
pub mod channel;
pub mod component;
pub mod emoji;
pub mod event;
pub mod guild;
pub mod http;
pub mod id;
pub mod interaction;
pub mod invite;
pub mod message;
pub mod monetization;
pub mod oauth2;
pub mod permission;
pub mod role;
pub mod social;
pub mod sticker;
pub mod timestamp;
pub mod user;
pub mod voice;
pub mod webhook;
