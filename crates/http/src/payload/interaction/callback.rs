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

//! The callback payload an application sends for an interaction.
//!
//! [`InteractionResponse`] is the body of
//! `POST /interactions/{interaction.id}/{interaction.token}/callback`.
//! The optional response body is modeled by
//! [`InteractionCallbackResponse`](cordion_model::interaction::InteractionCallbackResponse).
//!
//! Discord expects an initial response within three seconds of receiving the
//! interaction. For work that takes longer, send the appropriate deferred
//! callback first. The interaction token is then usable for followups and
//! edits for up to 15 minutes from the interaction.

use std::borrow::Cow;

use cordion_model::application_command::CommandOptionChoice;
use cordion_model::component::Component;
use cordion_model::interaction::InteractionCallbackType;
use cordion_model::message::{Embed, MessageFlags};
use serde::Serialize;

use crate::payload::message::attachment::AttachmentRequest;
use crate::payload::message::mentions::AllowedMentions;
use crate::payload::message::poll::PollCreatePayload;

/// A response to an [`Interaction`](cordion_model::interaction::Interaction).
///
/// Match [`kind`](Self::kind) to the appropriate [`data`](Self::data) variant.
/// The fields are serialized independently; this type does not check that
/// Discord accepts the combination.
///
/// See [Discord's interaction response object][object] for details.
///
/// [object]: https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object
#[derive(Clone, PartialEq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct InteractionResponse<'a> {
    /// The callback type, serialized as `type`.
    #[serde(rename = "type")]
    pub kind: InteractionCallbackType,

    /// The callback data, when the callback type carries a payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<InteractionCallbackData<'a>>,
}

/// The message data of an [`InteractionCallbackData`].
///
/// Every field is optional because the same payload is used for updating an
/// existing message, where only the changed fields are sent. Creating a new
/// message requires at least `content`, `embeds`, `components`, or `poll`.
///
/// Optional fields are omitted during serialization when `None`.
///
/// See [Discord's interaction callback data structure][data] for details.
///
/// [data]: https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object-interaction-callback-data-structure
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct InteractionCallbackMessage<'a> {
    /// Whether the response is text-to-speech.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts: Option<bool>,

    /// The message content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Cow<'a, str>>,

    /// The message embeds, up to ten.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Cow<'a, [Embed]>>,

    /// Mention restrictions for the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<Cow<'a, AllowedMentions<'a>>>,

    /// Message flags.
    ///
    /// Only `SUPPRESS_EMBEDS`, `EPHEMERAL`, `IS_COMPONENTS_V2`,
    /// `IS_VOICE_MESSAGE`, and `SUPPRESS_NOTIFICATIONS` can be set.
    /// With `DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE`, only `EPHEMERAL` is valid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,

    /// The message components.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Cow<'a, [Component]>>,

    /// Partial attachments with filenames and descriptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Cow<'a, [AttachmentRequest<'a>]>>,

    /// Poll creation data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<PollCreatePayload<'a>>,
}

/// The data payload of an [`InteractionResponse`].
///
/// The correct variant depends on the callback type. Discord documents message
/// data for `CHANNEL_MESSAGE_WITH_SOURCE`, `DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE`,
/// `DEFERRED_UPDATE_MESSAGE`, and `UPDATE_MESSAGE`; autocomplete choices for
/// `APPLICATION_COMMAND_AUTOCOMPLETE_RESULT`; and modal data for `MODAL`.
///
/// Variants serialize directly as the contents of `data`, without a separate
/// variant name in JSON. The `type` field of the surrounding
/// [`InteractionResponse`] determines how Discord interprets those contents.
///
/// See [Discord's interaction callback data structure][data] for details.
///
/// [data]: https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object-interaction-callback-data-structure
#[derive(Clone, PartialEq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(untagged)]
pub enum InteractionCallbackData<'a> {
    /// Autocomplete choices, up to 25.
    Autocomplete {
        /// The suggested choices.
        choices: Cow<'a, [CommandOptionChoice]>,
    },

    /// Modal data.
    Modal {
        /// The modal's developer-defined identifier, between 1 and 100
        /// characters.
        custom_id: Cow<'a, str>,

        /// The modal title, up to 45 characters.
        title: Cow<'a, str>,

        /// The components that make up the modal, from one to five.
        components: Cow<'a, [Component]>,
    },

    /// Message data.
    Message(Box<InteractionCallbackMessage<'a>>),
}
