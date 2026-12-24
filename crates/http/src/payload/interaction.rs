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

//! Payloads for interaction followup endpoints.
//!
//! Followups use the application ID and interaction token in the route.
//! [`CreateFollowupMessagePayload`] and [`EditFollowupMessagePayload`] contain
//! their JSON bodies. To acknowledge the interaction in the first place, use
//! the separate [`callback`] body.

pub mod callback;

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::component::Component;
use cordion_model::message::{Embed, MessageFlags};
use serde::Serialize;

use crate::patch::Patch;
use crate::payload::message::attachment::AttachmentRequest;
use crate::payload::message::mentions::AllowedMentions;
use crate::payload::message::poll::PollCreatePayload;

/// The body of `POST /webhooks/{application.id}/{interaction.token}`.
///
/// Creates a followup message for an interaction. Discord documents this
/// endpoint as behaving like [Execute Webhook](crate::payload::webhook::ExecuteWebhookPayload), so the same
/// message fields are accepted; the `username`, `avatar_url`, and `thread_id`
/// parameters are the documented exceptions and are therefore not modeled.
/// All fields are optional and are omitted during serialization when `None`,
/// and at least one of `content`, `embeds`, `components`, `attachments`, or
/// `poll` must be present on the wire.
///
/// Discord always waits for the message on this endpoint, unlike an ordinary
/// webhook execution where `wait` is a query parameter. To edit a deferred
/// original response, use the Edit Original Interaction Response endpoint
/// rather than relying on the deprecated followup behavior that edits it.
///
/// Interaction followup messages are additionally limited to five per
/// interaction when the interaction was authorized only for a user-installed
/// application.
///
/// See [Discord's create followup message endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/interactions/receiving-and-responding#create-followup-message
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateFollowupMessagePayload<'a> {
    /// The message contents, up to 2000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Cow<'a, str>>,

    /// Whether the message is a text-to-speech message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,

    /// Embedded rich content, up to ten embeds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Cow<'a, [Embed]>>,

    /// Mention restrictions for the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<Cow<'a, AllowedMentions<'a>>>,

    /// The components to include with the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Cow<'a, [Component]>>,

    /// Metadata for retained and newly uploaded attachments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Cow<'a, [AttachmentRequest<'a>]>>,

    /// Message flags combined as a bitfield.
    ///
    /// Followup messages can use `EPHEMERAL` to stay visible to the invoking
    /// user only and `IS_COMPONENTS_V2` for a component-driven message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,

    /// The name of the thread to create.
    ///
    /// Requires the interaction's channel to be a forum or media channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_name: Option<Cow<'a, str>>,

    /// The IDs of the tags to apply to the created thread.
    ///
    /// Requires the interaction's channel to be a forum or media channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Cow<'a, [ChannelId]>>,

    /// The poll to attach to the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<PollCreatePayload<'a>>,
}

/// The body of `PATCH /webhooks/{application.id}/{interaction.token}/messages/{message.id}`.
///
/// Edits a followup message. Discord documents this endpoint as behaving like
/// [Edit Webhook Message](crate::payload::webhook::EditWebhookMessagePayload), so the same message fields are
/// accepted. Each field is a [`Patch`]: `Patch::Unchanged` omits the key,
/// `Patch::Null` writes `null`, and `Patch::Set` writes a value.
///
/// See [Discord's edit followup message endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/interactions/receiving-and-responding#edit-followup-message
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct EditFollowupMessagePayload<'a> {
    /// The new message contents, up to 2000 characters.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub content: Patch<Cow<'a, str>>,

    /// Embedded rich content, up to ten embeds.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub embeds: Patch<Cow<'a, [Embed]>>,

    /// Message flags combined as a bitfield.
    ///
    /// Discord only accepts [`MessageFlags::SUPPRESS_EMBEDS`] and
    /// [`MessageFlags::IS_COMPONENTS_V2`] here, and
    /// [`MessageFlags::IS_COMPONENTS_V2`] can only be set.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub flags: Patch<MessageFlags>,

    /// Mention restrictions for the message.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub allowed_mentions: Patch<Cow<'a, AllowedMentions<'a>>>,

    /// The components to include with the message.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub components: Patch<Cow<'a, [Component]>>,

    /// The attachments to keep on the message after the edit, with their
    /// metadata.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub attachments: Patch<Cow<'a, [AttachmentRequest<'a>]>>,

    /// The poll to attach to the message.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub poll: Patch<PollCreatePayload<'a>>,
}
