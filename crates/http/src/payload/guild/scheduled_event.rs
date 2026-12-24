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

//! Payloads for scheduled event endpoints.
//!
//! These bodies use `SystemTime` for event times and serialize them as
//! ISO 8601 timestamps. Choose the entity type first: voice and stage events
//! need a channel, while external events need a location and an end time.
//! The event Discord returns is modeled by
//! [`GuildScheduledEvent`](cordion_model::guild::GuildScheduledEvent).

use std::borrow::Cow;
use std::time::SystemTime;

use cordion_model::channel::ChannelId;
use cordion_model::guild::{
    GuildScheduledEventEntityMetadata, GuildScheduledEventEntityType,
    GuildScheduledEventPrivacyLevel, GuildScheduledEventRecurrenceRule, GuildScheduledEventStatus,
};
use serde::Serialize;

use crate::patch::Patch;

/// The body of `POST /guilds/{guild.id}/scheduled-events`.
///
/// Discord documents [`name`](Self::name),
/// [`privacy_level`](Self::privacy_level),
/// [`scheduled_start_time`](Self::scheduled_start_time), and
/// [`entity_type`](Self::entity_type) as required and the remaining fields as
/// optional, so the optional fields are omitted during serialization when
/// `None`.
///
/// [`channel_id`](Self::channel_id) and [`entity_metadata`](Self::entity_metadata)
/// depend on [`entity_type`](Self::entity_type). For `STAGE_INSTANCE` and
/// `VOICE`, set `channel_id` and omit `entity_metadata`. For `EXTERNAL`, omit
/// `channel_id` and provide both `entity_metadata` with a `location` and
/// [`scheduled_end_time`](Self::scheduled_end_time).
///
/// [`image`](Self::image) carries image data as a [Data URI scheme] string, for
/// example `data:image/png;base64,BASE64_ENCODED_PNG_IMAGE_DATA`.
///
/// See [Discord's create guild scheduled event endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild-scheduled-event#create-guild-scheduled-event
/// [Data URI scheme]: https://docs.discord.com/developers/reference#image-data
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGuildScheduledEventPayload<'a> {
    /// The channel where the event is hosted.
    ///
    /// Required for events with [`GuildScheduledEventEntityType::STAGE_INSTANCE`]
    /// and [`GuildScheduledEventEntityType::VOICE`]; Discord documents it as
    /// optional for events with [`GuildScheduledEventEntityType::EXTERNAL`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,

    /// Additional metadata for the event.
    ///
    /// Required with a non-null `location` for events with
    /// [`GuildScheduledEventEntityType::EXTERNAL`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_metadata: Option<Cow<'a, GuildScheduledEventEntityMetadata>>,

    /// The event's name, between 1 and 100 characters.
    pub name: Cow<'a, str>,

    /// The event's privacy level.
    pub privacy_level: GuildScheduledEventPrivacyLevel,

    /// When the event starts.
    #[serde(with = "cordion_model::timestamp")]
    pub scheduled_start_time: SystemTime,

    /// When the event ends.
    ///
    /// Required by Discord for events with
    /// [`GuildScheduledEventEntityType::EXTERNAL`].
    #[serde(
        default,
        with = "cordion_model::timestamp::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub scheduled_end_time: Option<SystemTime>,

    /// The event's description, between 1 and 1000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// The event's entity type.
    pub entity_type: GuildScheduledEventEntityType,

    /// The event's cover image as image data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Cow<'a, str>>,

    /// The definition for how often the event recurs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recurrence_rule: Option<Cow<'a, GuildScheduledEventRecurrenceRule>>,
}

/// The body of `PATCH /guilds/{guild.id}/scheduled-events/{guild_scheduled_event.id}`.
///
/// Discord documents every parameter of this endpoint as optional. Nullable
/// fields use [`Patch`]: `Patch::Unchanged` omits the key and leaves the event
/// unchanged, `Patch::Null` sends `null`, and `Patch::Set` sets the value.
/// Every other optional field is omitted during serialization when `None`.
///
/// To convert a channel event to an external event, set
/// [`channel_id`](Self::channel_id) to `Patch::Null` as Discord requires an
/// explicit `channel_id: null` for that transition.
///
/// Discord silently discards [`entity_metadata`](Self::entity_metadata) for
/// events that are not [`GuildScheduledEventEntityType::EXTERNAL`].
///
/// [`image`](Self::image) carries image data as a [Data URI scheme] string, for
/// example `data:image/png;base64,BASE64_ENCODED_PNG_IMAGE_DATA`.
///
/// See [Discord's modify guild scheduled event endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild-scheduled-event#modify-guild-scheduled-event
/// [Data URI scheme]: https://docs.discord.com/developers/reference#image-data
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildScheduledEventPayload<'a> {
    /// The channel where the event is hosted.
    ///
    /// Discord documents this field as nullable and requires `null` when the
    /// event's [`entity_type`](Self::entity_type) changes to
    /// [`GuildScheduledEventEntityType::EXTERNAL`]; an omitted field leaves the
    /// channel unchanged.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub channel_id: Patch<ChannelId>,

    /// Additional metadata for the event.
    ///
    /// Required with a `location` field when the event's
    /// [`entity_type`](Self::entity_type) changes to
    /// [`GuildScheduledEventEntityType::EXTERNAL`].
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub entity_metadata: Patch<Cow<'a, GuildScheduledEventEntityMetadata>>,

    /// The event's name, between 1 and 100 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The event's privacy level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<GuildScheduledEventPrivacyLevel>,

    /// When the event starts.
    #[serde(
        default,
        with = "cordion_model::timestamp::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub scheduled_start_time: Option<SystemTime>,

    /// When the event ends.
    ///
    /// Required by Discord when the event's
    /// [`entity_type`](Self::entity_type) changes to
    /// [`GuildScheduledEventEntityType::EXTERNAL`].
    #[serde(
        default,
        with = "cordion_model::timestamp::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub scheduled_end_time: Option<SystemTime>,

    /// The event's description, between 1 and 1000 characters.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub description: Patch<Cow<'a, str>>,

    /// The event's entity type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<GuildScheduledEventEntityType>,

    /// The event's status.
    ///
    /// Use this field to start or end an event. Discord only permits the
    /// transitions `SCHEDULED -> ACTIVE`, `ACTIVE -> COMPLETED`, and
    /// `SCHEDULED -> CANCELED`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<GuildScheduledEventStatus>,

    /// The event's cover image as image data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Cow<'a, str>>,

    /// The definition for how often the event recurs.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub recurrence_rule: Patch<Cow<'a, GuildScheduledEventRecurrenceRule>>,
}
