/*
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

//! Payloads for member endpoints.

use std::borrow::Cow;
use std::time::SystemTime;

use cordion_model::channel::ChannelId;
use cordion_model::guild::GuildMemberFlags;
use cordion_model::role::RoleId;
use serde::Serialize;

/// The body of `PUT /guilds/{guild.id}/members/{user.id}`.
///
/// All fields except [`access_token`](Self::access_token) are optional and are
/// omitted during serialization when `None`. See [Discord's add guild member
/// endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#add-guild-member
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct AddGuildMemberPayload<'a> {
    /// The `OAuth2` access token granted with the `guilds.join` scope.
    pub access_token: Cow<'a, str>,

    /// The member's nickname.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nick: Option<Cow<'a, str>>,

    /// The role IDs to assign to the member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Cow<'a, [RoleId]>>,

    /// Whether the member is muted in voice channels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,

    /// Whether the member is deafened in voice channels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deaf: Option<bool>,
}

/// The body of `PATCH /guilds/{guild.id}/members/{user.id}`.
///
/// Discord documents every field as optional and nullable. Omitted fields
/// leave the member unchanged, but a field that Discord defines as cleared by
/// `null` cannot express that here; use
/// [`communication_disabled_until`](Self::communication_disabled_until) with a
/// timestamp in the past to remove a timeout. See [Discord's modify guild member
/// endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild-member
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildMemberPayload<'a> {
    /// The member's nickname.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nick: Option<Cow<'a, str>>,

    /// The role IDs to assign to the member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Cow<'a, [RoleId]>>,

    /// Whether the member is muted in voice channels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,

    /// Whether the member is deafened in voice channels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deaf: Option<bool>,

    /// The ID of the channel to move the member to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,

    /// When the member's timeout expires.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "cordion_model::timestamp::option"
    )]
    pub communication_disabled_until: Option<SystemTime>,

    /// The member's guild member flags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<GuildMemberFlags>,
}

/// The body of `PATCH /guilds/{guild.id}/members/@me`.
///
/// All fields are optional and are omitted during serialization when `None`.
/// See [Discord's modify current member endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-current-member
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyCurrentMemberPayload<'a> {
    /// The member's nickname in the guild.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nick: Option<Cow<'a, str>>,

    /// The member's guild banner hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub banner: Option<Cow<'a, str>>,

    /// The member's guild avatar hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Cow<'a, str>>,

    /// The member's guild bio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bio: Option<Cow<'a, str>>,
}
