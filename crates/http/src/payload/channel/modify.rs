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

//! Request bodies for creating and modifying channels.
//!
//! [`CreateGuildChannelPayload`] is the body of `POST
//! /guilds/{guild.id}/channels`. [`ModifyGuildChannelPayload`],
//! [`ModifyGroupDmChannelPayload`], and [`ModifyThreadChannelPayload`] are the
//! three parameter tables of `PATCH /channels/{channel.id}`.
//!
//! Check the field documentation when building an edit. Nullable fields use
//! [`Patch`](crate::patch::Patch): `Patch::Unchanged` omits the key and
//! preserves the current value, `Patch::Null` sends `null` and resets it, and
//! `Patch::Set` sets a value. Other optional fields use `Option` and are
//! omitted when `None`; for example, [`ModifyGuildChannelPayload::name`] set
//! to `None` omits the key. The edit body also depends on the kind of channel;
//! a group DM and a thread use different field sets.
//!
//! See [Discord's channel resource][resource] for details.
//!
//! [resource]: https://docs.discord.com/developers/resources/channel

use std::borrow::Cow;

use cordion_model::channel::{
    ChannelFlags, ChannelId, ChannelType, DefaultReaction, ForumLayout, ForumTag, ForumTagId,
    Overwrite, SortOrderMode, VideoQualityMode,
};
use serde::Serialize;

use crate::patch::Patch;

/// The body of `POST /guilds/{guild.id}/channels`.
///
/// Discord documents every parameter as optional and nullable except
/// [`name`](Self::name). Every other field is therefore serialized as `null`
/// when it is `None`, which Discord reads as "use the default"; a request that
/// only names a new channel carries the remaining fields as explicit `null`s.
///
/// See [Discord's create guild channel endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#create-guild-channel
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
pub struct CreateGuildChannelPayload<'a> {
    /// The channel's name, between 1 and 100 characters.
    ///
    /// This is the only field Discord does not document as nullable.
    pub name: Cow<'a, str>,

    /// The channel's type, serialized as `type`.
    ///
    /// Nullable: `None` is serialized as `null`.
    #[serde(rename = "type")]
    pub kind: Option<ChannelType>,

    /// The channel's topic.
    ///
    /// Up to 1024 characters. Nullable: `None` is serialized as `null`.
    pub topic: Option<Cow<'a, str>>,

    /// The bitrate of a voice or stage channel in bits per second, at least
    /// 8000.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub bitrate: Option<u64>,

    /// The user limit of a voice or stage channel, where `0` means no limit.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub user_limit: Option<u64>,

    /// Seconds a user must wait before sending another message, from 0 through
    /// 21600.
    ///
    /// Bots and users with [`BYPASS_SLOWMODE`](cordion_model::permission::Permission::BYPASS_SLOWMODE)
    /// are unaffected.
    /// Nullable: `None` is serialized as `null`.
    pub rate_limit_per_user: Option<u64>,

    /// The channel's sorting position, where channels sharing a position are
    /// sorted by ID.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub position: Option<i32>,

    /// The channel's permission overwrites for roles and members.
    ///
    /// Discord accepts partial overwrite objects whose `allow` and `deny` keys
    /// may be omitted; this type always sends both, and Discord reads an omitted
    /// or `null` value as `"0"`. Nullable: `None` is serialized as `null`.
    pub permission_overwrites: Option<Cow<'a, [Overwrite]>>,

    /// The ID of the parent category of the channel.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub parent_id: Option<ChannelId>,

    /// Whether the channel is age-restricted.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub nsfw: Option<bool>,

    /// The voice region ID of a voice or stage channel.
    ///
    /// Discord selects the region automatically when this is `null`. Nullable:
    /// `None` is serialized as `null`.
    pub rtc_region: Option<Cow<'a, str>>,

    /// The camera video quality mode of a voice or stage channel.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub video_quality_mode: Option<VideoQualityMode>,

    /// The default auto-archive duration, in minutes, that clients use for new
    /// threads in the channel.
    ///
    /// Discord accepts `60`, `1440`, `4320`, and `10080`. Nullable: `None` is
    /// serialized as `null`.
    pub default_auto_archive_duration: Option<u16>,

    /// The emoji shown in the add-reaction button of a new `GUILD_FORUM` or
    /// `GUILD_MEDIA` thread.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub default_reaction_emoji: Option<Cow<'a, DefaultReaction>>,

    /// The tags available in a `GUILD_FORUM` or `GUILD_MEDIA` channel, up to 20.
    ///
    /// Discord only requires [`ForumTag::name`] for each tag, so the other
    /// fields are sent as the application provides them. Nullable: `None` is
    /// serialized as `null`.
    pub available_tags: Option<Cow<'a, [ForumTag]>>,

    /// The default sort order of posts in a `GUILD_FORUM` or `GUILD_MEDIA`
    /// channel.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub default_sort_order: Option<SortOrderMode>,

    /// The default forum layout of a `GUILD_FORUM` channel.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub default_forum_layout: Option<ForumLayout>,

    /// The initial `rate_limit_per_user` copied to new threads in the channel.
    ///
    /// Discord copies this value when a thread is created and does not update it
    /// afterwards. Nullable: `None` is serialized as `null`.
    pub default_thread_rate_limit_per_user: Option<u64>,

    /// The channel's flags.
    ///
    /// Nullable: `None` is serialized as `null`.
    pub flags: Option<ChannelFlags>,
}

/// The guild-channel parameter table of `PATCH /channels/{channel.id}`.
///
/// Discord documents every parameter of the endpoint as optional. Nullable
/// fields use [`Patch`] so `Patch::Unchanged` leaves the current value,
/// `Patch::Null` resets it, and `Patch::Set` sets it. Every other optional
/// field is omitted when `None`.
///
/// See [Discord's modify channel endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/channel#modify-channel
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
pub struct ModifyGuildChannelPayload<'a> {
    /// The channel's name, between 1 and 100 characters.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The channel's type, serialized as `type`.
    ///
    /// Discord only supports converting between `GUILD_TEXT` and
    /// `GUILD_ANNOUNCEMENT`, and only in guilds with the `NEWS` feature.
    /// Optional; omitted from the request when `None`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<ChannelType>,

    /// The channel's sorting position, where channels sharing a position are
    /// sorted by ID.
    ///
    /// `Patch::Null` resets the position.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub position: Patch<i32>,

    /// The channel's topic.
    ///
    /// Up to 1024 characters, or up to 4096 for `GUILD_FORUM` and `GUILD_MEDIA`
    /// channels. `Patch::Null` clears the topic.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub topic: Patch<Cow<'a, str>>,

    /// Whether the channel is age-restricted.
    ///
    /// `Patch::Null` resets this setting.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub nsfw: Patch<bool>,

    /// Seconds a user must wait before sending another message, from 0 through
    /// 21600.
    ///
    /// Bots and users with [`BYPASS_SLOWMODE`](cordion_model::permission::Permission::BYPASS_SLOWMODE)
    /// are unaffected.
    /// `Patch::Null` resets the slowmode.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub rate_limit_per_user: Patch<u64>,

    /// The bitrate of a voice or stage channel in bits per second, at least
    /// 8000.
    ///
    /// `Patch::Null` resets the bitrate.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub bitrate: Patch<u64>,

    /// The user limit of a voice or stage channel, where `0` means no limit.
    ///
    /// `Patch::Null` resets the user limit.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub user_limit: Patch<u64>,

    /// The channel's permission overwrites for roles and members.
    ///
    /// Discord accepts partial overwrite objects whose `allow` and `deny` keys
    /// may be omitted; this type always sends both, and Discord reads an omitted
    /// or `null` value as `"0"`. Modifying overwrites requires the
    /// `MANAGE_ROLES` permission. `Patch::Null` resets the overwrites.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub permission_overwrites: Patch<Cow<'a, [Overwrite]>>,

    /// The ID of the new parent category of the channel.
    ///
    /// `Patch::Null` removes the channel from its parent category.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub parent_id: Patch<ChannelId>,

    /// The voice region ID of a voice or stage channel.
    ///
    /// Discord selects the region automatically when this is `null`.
    /// `Patch::Null` clears the region override.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub rtc_region: Patch<Cow<'a, str>>,

    /// The camera video quality mode of a voice or stage channel.
    ///
    /// `Patch::Null` resets the video quality mode.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub video_quality_mode: Patch<VideoQualityMode>,

    /// The default auto-archive duration, in minutes, that clients use for new
    /// threads in the channel.
    ///
    /// Discord accepts `60`, `1440`, `4320`, and `10080`. `Patch::Null` resets
    /// the duration.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub default_auto_archive_duration: Patch<u16>,

    /// The channel's flags.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ChannelFlags>,

    /// The tags usable in a `GUILD_FORUM` or `GUILD_MEDIA` channel, up to 20.
    ///
    /// Discord only requires [`ForumTag::name`] for each tag, so the other
    /// fields are sent as the application provides them. Optional; omitted from
    /// the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tags: Option<Cow<'a, [ForumTag]>>,

    /// The emoji shown in the add-reaction button of a new `GUILD_FORUM` or
    /// `GUILD_MEDIA` thread.
    ///
    /// `Patch::Null` clears the emoji.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub default_reaction_emoji: Patch<Cow<'a, DefaultReaction>>,

    /// The initial `rate_limit_per_user` copied to new threads in the channel.
    ///
    /// Discord copies this value when a thread is created and does not update it
    /// afterwards. Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thread_rate_limit_per_user: Option<u64>,

    /// The default sort order of posts in a `GUILD_FORUM` or `GUILD_MEDIA`
    /// channel.
    ///
    /// `Patch::Null` resets the sort order.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub default_sort_order: Patch<SortOrderMode>,

    /// The default forum layout of a `GUILD_FORUM` channel.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_forum_layout: Option<ForumLayout>,
}

/// The group-DM parameter table of `PATCH /channels/{channel.id}`.
///
/// See [Discord's modify channel endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/channel#modify-channel
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
pub struct ModifyGroupDmChannelPayload<'a> {
    /// The channel's name, between 1 and 100 characters.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The base64-encoded group DM icon.
    ///
    /// The data follows Discord's [image data][image] format. Optional; omitted
    /// from the request when `None`.
    ///
    /// [image]: https://docs.discord.com/developers/reference#image-data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Cow<'a, str>>,
}

/// The thread parameter table of `PATCH /channels/{channel.id}`.
///
/// Unarchiving a thread requires the `MANAGE_THREADS` permission unless the
/// request also sets [`locked`](Self::locked) to `false`.
///
/// See [Discord's modify channel endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/channel#modify-channel
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
pub struct ModifyThreadChannelPayload<'a> {
    /// The thread's name, between 1 and 100 characters.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// Whether the thread is archived.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,

    /// Minutes of inactivity before the thread stops appearing in the channel
    /// list.
    ///
    /// Discord accepts `60`, `1440`, `4320`, and `10080`. Optional; omitted from
    /// the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<u16>,

    /// Whether the thread is locked.
    ///
    /// Only users with [`MANAGE_THREADS`](cordion_model::permission::Permission::MANAGE_THREADS)
    /// can unarchive a locked thread. Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,

    /// Whether non-moderators can add other non-moderators to the thread.
    ///
    /// Only meaningful for private threads. Optional; omitted from the request
    /// when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,

    /// Seconds a user must wait before sending another message, from 0 through
    /// 21600.
    ///
    /// Bots and users with [`BYPASS_SLOWMODE`](cordion_model::permission::Permission::BYPASS_SLOWMODE)
    /// are unaffected.
    /// `Patch::Null` resets the slowmode.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub rate_limit_per_user: Patch<u64>,

    /// The thread's flags.
    ///
    /// `PINNED` can only be set on threads in forum and media channels.
    /// Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<ChannelFlags>,

    /// The IDs of the tags applied to the thread, up to five.
    ///
    /// Optional; omitted from the request when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_tags: Option<Cow<'a, [ForumTagId]>>,
}
