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

//! Payloads for REST voice state updates.
//!
//! These bodies change a guild member's voice state. Editing the bot's own
//! state uses [`ModifyCurrentUserVoiceStatePayload`]; editing another member
//! uses [`ModifyUserVoiceStatePayload`]. A voice channel's displayed status is
//! a different operation, modeled by [`crate::payload::channel::VoiceStatusPayload`].

use std::time::SystemTime;

use cordion_model::channel::ChannelId;
use serde::Serialize;

/// The body of `PATCH /guilds/{guild.id}/voice-states/@me`.
///
/// All fields are optional and are omitted during serialization when `None`.
/// The channel must be a stage channel and the target user must already have
/// joined it. See [Discord's modify current user voice state endpoint][endpoint]
/// for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/voice#modify-current-user-voice-state
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyCurrentUserVoiceStatePayload {
    /// The ID of the channel the user is currently in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,

    /// Whether to suppress the user from speaking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suppress: Option<bool>,

    /// When the user requested to speak.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "cordion_model::timestamp::option"
    )]
    pub request_to_speak_timestamp: Option<SystemTime>,
}

/// The body of `PATCH /guilds/{guild.id}/voice-states/{user.id}`.
///
/// All fields are optional and are omitted during serialization when `None`.
/// Requires the `MUTE_MEMBERS` permission. See [Discord's modify user voice
/// state endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/voice#modify-user-voice-state
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyUserVoiceStatePayload {
    /// The ID of the channel the user is currently in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,

    /// Whether to suppress the user from speaking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suppress: Option<bool>,
}
