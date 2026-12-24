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

//! Payloads for webhook endpoints.
//!
//! Webhook configuration uses [`CreateWebhookPayload`] and the two
//! modification bodies for their respective routes. Sending a message with
//! a webhook uses [`ExecuteWebhookPayload`]; changing a previously sent
//! message uses [`EditWebhookMessagePayload`]. The webhook token belongs in the
//! route, outside the body.

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::component::Component;
use cordion_model::message::{Embed, MessageFlags};
use serde::Serialize;

use crate::patch::Patch;
use crate::payload::message::attachment::AttachmentRequest;
use crate::payload::message::mentions::AllowedMentions;
use crate::payload::message::poll::PollCreatePayload;

/// The body of `PATCH /webhooks/{webhook.id}`.
///
/// [`name`](Self::name) and [`channel_id`](Self::channel_id) are omitted during
/// serialization when `None`. Discord documents `avatar` as nullable image
/// data, so it is a [`Patch`]: `Patch::Unchanged` omits it, `Patch::Null`
/// clears it, and `Patch::Set` sets it. See
/// [Discord's modify webhook endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/webhook#modify-webhook
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyWebhookPayload<'a> {
    /// The new default name of the webhook.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// Image data for the new default webhook avatar.
    ///
    /// Discord accepts a base64-encoded `data:` URI here. `Patch::Null` clears
    /// the avatar.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub avatar: Patch<Cow<'a, str>>,

    /// The ID of the channel the webhook should be moved to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
}

/// The body of `PATCH /webhooks/{webhook.id}/{webhook.token}`.
///
/// This is the token variant of [`ModifyWebhookPayload`]: it uses the webhook
/// token in the route and does not accept the `channel_id` field.
/// [`name`](Self::name) is omitted during serialization when `None`.
/// [`avatar`](Self::avatar) is a [`Patch`]: `Patch::Unchanged` omits it,
/// `Patch::Null` clears it, and `Patch::Set` sets it. See
/// [Discord's modify webhook with token endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/webhook#modify-webhook-with-token
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyWebhookWithTokenPayload<'a> {
    /// The new default name of the webhook.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// Image data for the new default webhook avatar.
    ///
    /// Discord accepts a base64-encoded `data:` URI here. `Patch::Null` clears
    /// the avatar.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub avatar: Patch<Cow<'a, str>>,
}

/// The body of `POST /webhooks/{webhook.id}/{webhook.token}`.
///
/// All fields are optional and are omitted during serialization when `None`.
/// Discord requires at least one of `content`, `embeds`, `components`,
/// `attachments`, or `poll`; the type models the wire shape and leaves that
/// rule to the API.
///
/// The `wait`, `thread_id`, and `with_components` parameters are query-string
/// parameters and are not part of this body. `files[n]` and `payload_json`
/// belong to `multipart/form-data` uploads and are not JSON body fields, so
/// newly uploaded files are referenced from [`attachments`](Self::attachments)
/// by their upload index instead.
///
/// For a forum or media webhook, use the `thread_id` query parameter to post
/// in an existing thread or [`thread_name`](Self::thread_name) to create one.
/// Use the `wait` query parameter to request the created message in the
/// response instead of `204 No Content`.
///
/// See [Discord's execute webhook endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/webhook#execute-webhook
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ExecuteWebhookPayload<'a> {
    /// The message contents, up to 2000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Cow<'a, str>>,

    /// An override for the webhook's default username.
    ///
    /// Not supported by interaction followup messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<Cow<'a, str>>,

    /// An override for the webhook's default avatar.
    ///
    /// Not supported by interaction followup messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<Cow<'a, str>>,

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
    ///
    /// Non-application-owned webhooks can only send non-interactive
    /// components, and Discord ignores this field unless the request also sets
    /// the `with_components` query parameter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Cow<'a, [Component]>>,

    /// Metadata for retained and newly uploaded attachments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Cow<'a, [AttachmentRequest<'a>]>>,

    /// Message flags combined as a bitfield.
    ///
    /// Discord only accepts [`MessageFlags::SUPPRESS_EMBEDS`],
    /// [`MessageFlags::SUPPRESS_NOTIFICATIONS`], and
    /// [`MessageFlags::IS_COMPONENTS_V2`] on this endpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,

    /// The name of the thread to create.
    ///
    /// Requires the webhook's channel to be a forum or media channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_name: Option<Cow<'a, str>>,

    /// The IDs of the tags to apply to the created thread.
    ///
    /// Requires the webhook's channel to be a forum or media channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Cow<'a, [ChannelId]>>,

    /// The poll to attach to the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<PollCreatePayload<'a>>,
}

/// The body of `PATCH /webhooks/{webhook.id}/{webhook.token}/messages/{message.id}`.
///
/// Each field is a [`Patch`]: `Patch::Unchanged` omits the key, `Patch::Null`
/// writes `null`, and `Patch::Set` writes a value. The `thread_id` and
/// `with_components` parameters are query-string parameters and are not part of
/// this body, and `files[n]` and `payload_json` are `multipart/form-data`
/// parameters that are not JSON body fields.
///
/// See [Discord's edit webhook message endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/webhook#edit-webhook-message
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct EditWebhookMessagePayload<'a> {
    /// The new message contents, up to 2000 characters.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub content: Patch<Cow<'a, str>>,

    /// Embedded rich content, up to ten embeds.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub embeds: Patch<Cow<'a, [Embed]>>,

    /// Message flags combined as a bitfield.
    ///
    /// Discord only accepts [`MessageFlags::SUPPRESS_EMBEDS`] and
    /// [`MessageFlags::IS_COMPONENTS_V2`] on this endpoint, and
    /// [`MessageFlags::IS_COMPONENTS_V2`] can only be set.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub flags: Patch<MessageFlags>,

    /// Mention restrictions for the message.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub allowed_mentions: Patch<Cow<'a, AllowedMentions<'a>>>,

    /// The components to include with the message.
    ///
    /// Non-application-owned webhooks can only send non-interactive
    /// components, and Discord ignores this field unless the request also sets
    /// the `with_components` query parameter.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub components: Patch<Cow<'a, [Component]>>,

    /// The attachments to keep on the message after the edit, with their
    /// metadata.
    ///
    /// Discord requires this list to contain every attachment that should
    /// remain, including newly uploaded files.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub attachments: Patch<Cow<'a, [AttachmentRequest<'a>]>>,

    /// The poll to attach to the message.
    ///
    /// Discord only accepts a poll when editing a deferred interaction
    /// response.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub poll: Patch<PollCreatePayload<'a>>,
}

/// The body of `POST /channels/{channel.id}/webhooks`.
///
/// Discord requires a [`name`](Self::name). This type allows it to be unset,
/// in which case it is omitted from the body. [`avatar`](Self::avatar) is
/// optional and accepts base64-encoded image data.
///
/// See [Discord's create webhook endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/webhook#create-webhook
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateWebhookPayload<'a> {
    /// The webhook's name, between 1 and 80 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// Image data for the webhook's default avatar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Cow<'a, str>>,
}
