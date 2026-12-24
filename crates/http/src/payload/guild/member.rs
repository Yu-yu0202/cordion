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

//! Payloads for member endpoints.

use std::borrow::Cow;
use std::time::SystemTime;

use cordion_model::channel::ChannelId;
use cordion_model::guild::GuildMemberFlags;
use cordion_model::role::RoleId;
use serde::Serialize;

use crate::patch::Patch;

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
/// Discord documents every field as optional and nullable. Each field is a
/// [`Patch`]: `Patch::Unchanged` omits the key and leaves the member unchanged,
/// `Patch::Null` clears or resets it, and `Patch::Set` sets it. See [Discord's
/// modify guild member endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild-member
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildMemberPayload<'a> {
    /// The member's nickname.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub nick: Patch<Cow<'a, str>>,

    /// The role IDs to assign to the member.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub roles: Patch<Cow<'a, [RoleId]>>,

    /// Whether the member is muted in voice channels.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub mute: Patch<bool>,

    /// Whether the member is deafened in voice channels.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub deaf: Patch<bool>,

    /// The ID of the channel to move the member to.
    ///
    /// When set to `null`, this disconnects the member from voice.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub channel_id: Patch<ChannelId>,

    /// When the member's timeout expires.
    ///
    /// `Patch::Null` removes the timeout.
    #[serde(
        default,
        skip_serializing_if = "Patch::is_unchanged",
        with = "crate::patch::timestamp"
    )]
    pub communication_disabled_until: Patch<SystemTime>,

    /// The member's guild member flags.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub flags: Patch<GuildMemberFlags>,
}

/// The body of `PATCH /guilds/{guild.id}/members/@me`.
///
/// Nullable fields use [`Patch`]: `Patch::Unchanged` omits the key and leaves
/// the current value, `Patch::Null` clears it, and `Patch::Set` sets it.
/// [`bio`](Self::bio) is omitted during serialization when `None`. See
/// [Discord's modify current member endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-current-member
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyCurrentMemberPayload<'a> {
    /// The member's nickname in the guild.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub nick: Patch<Cow<'a, str>>,

    /// The member's guild banner hash.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub banner: Patch<Cow<'a, str>>,

    /// The member's guild avatar hash.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub avatar: Patch<Cow<'a, str>>,

    /// The member's guild bio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bio: Option<Cow<'a, str>>,
}
