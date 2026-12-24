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

//! Payloads for message endpoints.
//!
//! [`CreateMessagePayload`] omits unset fields. [`EditMessagePayload`] uses
//! [`Patch`](crate::patch::Patch) so each field can be omitted, explicitly
//! cleared with `null`, or set to a value. [`BulkDeleteMessagesPayload`]
//! carries IDs rather than message objects.
//!
//! Multipart uploads send the file contents separately from the JSON body.
//! The [`attachment`] module models the metadata carried in that JSON.
//! Use [`mentions`] to control mention parsing and [`poll`] to attach a new
//! poll. The returned message is modeled by
//! [`Message`](cordion_model::message::Message).

pub mod attachment;
pub mod mentions;
pub mod poll;

use std::borrow::Cow;

use cordion_model::component::Component;
use cordion_model::message::{
    Embed, MessageFlags, MessageId, MessageNonce, MessageReference, SharedClientTheme,
};
use cordion_model::sticker::StickerId;
use serde::Serialize;

use crate::patch::Patch;
use crate::payload::message::attachment::AttachmentRequest;
use crate::payload::message::mentions::AllowedMentions;
use crate::payload::message::poll::PollCreatePayload;

/// The body of `POST /channels/{channel.id}/messages`.
///
/// Discord requires at least one of [`content`](Self::content),
/// [`embeds`](Self::embeds), [`sticker_ids`](Self::sticker_ids),
/// [`components`](Self::components), [`poll`](Self::poll),
/// [`shared_client_theme`](Self::shared_client_theme), or a `files[n]` upload,
/// except when [`message_reference`](Self::message_reference) makes the message
/// a reply or a forward. The `files[n]` contents and the `payload_json` form
/// field belong to a `multipart/form-data` body, which this JSON model does not
/// carry; [`attachments`](Self::attachments) carries their metadata.
///
/// Every field is optional and is omitted when `None`.
///
/// See [Discord's create message endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/message#create-message
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateMessagePayload<'a> {
    /// The message's contents, up to 2000 characters.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Cow<'a, str>>,

    /// A value used to verify the message was sent, up to 25 characters.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonce: Option<MessageNonce>,

    /// Whether the message is a text-to-speech message.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,

    /// The message's `rich` embeds, up to ten.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Cow<'a, [Embed]>>,

    /// Mention restrictions for the message.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<Cow<'a, AllowedMentions<'a>>>,

    /// The reference that makes this message a reply or a forward.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<Cow<'a, MessageReference>>,

    /// The message's components.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Cow<'a, [Component]>>,

    /// The IDs of up to three guild stickers to send with the message.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker_ids: Option<Cow<'a, [StickerId]>>,

    /// Metadata for the attachments sent with the message.
    ///
    /// The files themselves are uploaded as `multipart/form-data` parts, which
    /// this JSON model does not carry. Optional; omitted from the request when
    /// `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Cow<'a, [AttachmentRequest<'a>]>>,

    /// The message's flags.
    ///
    /// Discord only accepts `SUPPRESS_EMBEDS`, `SUPPRESS_NOTIFICATIONS`,
    /// `IS_VOICE_MESSAGE`, and `IS_COMPONENTS_V2`; once `IS_COMPONENTS_V2` is
    /// set it cannot be removed, and the message may then only carry
    /// [`components`](Self::components). Optional; omitted from the request when
    /// `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,

    /// Whether an existing message with the same author and
    /// [`nonce`](Self::nonce) should be returned instead of creating a new
    /// message.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enforce_nonce: Option<bool>,

    /// The poll to attach to the message.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<PollCreatePayload<'a>>,

    /// The custom client-side theme to share with the message.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_client_theme: Option<Cow<'a, SharedClientTheme>>,
}

/// The body of `PATCH /channels/{channel.id}/messages/{message.id}`.
///
/// Discord documents every parameter as optional and nullable. Each field is
/// a [`Patch`]: `Patch::Unchanged` omits the key, `Patch::Null` writes `null`,
/// and `Patch::Set` writes a value (including an empty collection such as
/// `[]`). For example, when switching to `IS_COMPONENTS_V2`, clear
/// [`content`](Self::content) with `Patch::Null` and send an empty list for
/// [`embeds`](Self::embeds) if the message had embeds.
///
/// The author can edit content, embeds, flags, and components. Other users can
/// only edit flags, and need `MANAGE_MESSAGES` in the channel. Include any
/// desired mention restrictions again when editing content; Discord does not
/// reuse the ones from message creation. `files[n]` and `payload_json` are
/// multipart form fields, separate from this JSON body.
///
/// See [Discord's edit message endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/message#edit-message
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct EditMessagePayload<'a> {
    /// The message's contents, up to 2000 characters.
    ///
    /// `Patch::Null` clears the content; `Patch::Unchanged` leaves it
    /// unchanged.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub content: Patch<Cow<'a, str>>,

    /// The message's `rich` embeds, up to ten.
    ///
    /// `Patch::Null` clears the embeds; `Patch::Set` with an empty vector
    /// clears the embeds of a message that uses the `IS_COMPONENTS_V2` layout.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub embeds: Patch<Cow<'a, [Embed]>>,

    /// The message's flags.
    ///
    /// Discord only accepts `SUPPRESS_EMBEDS`, which can be both set and unset,
    /// and `IS_COMPONENTS_V2`, which can only be set. Send every bit the message
    /// should keep. `Patch::Null` clears the flags.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub flags: Patch<MessageFlags>,

    /// Mention restrictions for the message.
    ///
    /// `Patch::Null` clears the restrictions.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub allowed_mentions: Patch<Cow<'a, AllowedMentions<'a>>>,

    /// The message's components.
    ///
    /// `Patch::Null` clears the components.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub components: Patch<Cow<'a, [Component]>>,

    /// The attachments the message should keep after the edit, with their
    /// metadata.
    ///
    /// On API v10, when you send an attachment array, list both the retained
    /// attachments and any new uploads. An empty array retains no attachments.
    /// `Patch::Null` clears the attachments. The files themselves are sent as
    /// multipart parts.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub attachments: Patch<Cow<'a, [AttachmentRequest<'a>]>>,
}

/// The body of `POST /channels/{channel.id}/messages/bulk-delete`.
///
/// Discord deletes 2 to 100 messages that are younger than two weeks per
/// request; duplicate IDs are rejected. Only usable on guild channels, and
/// requires the `MANAGE_MESSAGES` permission.
///
/// See [Discord's bulk delete messages endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/message#bulk-delete-messages
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct BulkDeleteMessagesPayload<'a> {
    /// The IDs of the messages to delete, at least 2 and at most 100.
    pub messages: Cow<'a, [MessageId]>,
}
