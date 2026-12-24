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

//! Payloads for stage instance endpoints.

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::guild::{GuildScheduledEventId, StagePrivacyLevel};
use serde::Serialize;

/// The body of `POST /stage-instances`.
///
/// Discord documents [`channel_id`](Self::channel_id) and
/// [`topic`](Self::topic) as required and the remaining fields as optional, so
/// the optional fields are omitted during serialization when `None`.
///
/// See [Discord's create stage instance endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/stage-instance#create-stage-instance
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateStageInstancePayload<'a> {
    /// The ID of the stage channel.
    pub channel_id: ChannelId,

    /// The topic of the Stage instance, between 1 and 120 characters.
    pub topic: Cow<'a, str>,

    /// The Stage instance's privacy level.
    ///
    /// Discord documents this field as optional and defaults it to
    /// [`StagePrivacyLevel::GUILD_ONLY`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<StagePrivacyLevel>,

    /// Whether to notify `@everyone` that a Stage instance has started.
    ///
    /// The stage moderator must have the `MENTION_EVERYONE` permission for this
    /// notification to be sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_start_notification: Option<bool>,

    /// The scheduled event associated with this Stage instance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_scheduled_event_id: Option<GuildScheduledEventId>,
}

/// The body of `PATCH /stage-instances/{channel.id}`.
///
/// Discord documents every parameter of this endpoint as optional, so each
/// field is omitted during serialization when `None` and an omitted field
/// leaves the Stage instance unchanged.
///
/// See [Discord's modify stage instance endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/stage-instance#modify-stage-instance
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyStageInstancePayload<'a> {
    /// The topic of the Stage instance, between 1 and 120 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<Cow<'a, str>>,

    /// The Stage instance's privacy level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<StagePrivacyLevel>,
}
