/*
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

//! Payloads for guild management endpoints.
//!
//! [`ModifyGuildPayload`] changes the guild's own settings. For bulk channel
//! reordering, serialize a list of [`ModifyGuildChannelPosition`] entries as
//! the request body. To change a single channel's settings instead, see
//! [`crate::payload::channel::modify`].
//!
//! | Use case | Modules |
//! | - | - |
//! | Members, bans, pruning, and role management | [`member`], [`ban`], [`prune`], [`role`] |
//! | Onboarding, welcome screens, widgets, and templates | [`onboarding`], [`welcome_screen`], [`widget`], [`template`] |
//! | Incident actions | [`incidents_data`] |
//! | Scheduled events, stage instances, and soundboard | [`scheduled_event`], [`stage_instance`], [`soundboard`] |

pub mod ban;
pub mod incidents_data;
pub mod member;
pub mod onboarding;
pub mod prune;
pub mod role;
pub mod scheduled_event;
pub mod soundboard;
pub mod stage_instance;
pub mod template;
pub mod welcome_screen;
pub mod widget;

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::guild::{
    DefaultMessageNotificationLevel, ExplicitContentFilterLevel, GuildFeature, SystemChannelFlags,
    VerificationLevel,
};
use serde::Serialize;

/// The body of `PATCH /guilds/{guild.id}`.
///
/// Discord documents every parameter of this endpoint as optional, so every
/// field is omitted during serialization when `None` and an omitted field
/// leaves the guild unchanged. Because omission means "leave unchanged", the
/// fields Discord documents as nullable cannot be cleared by sending `null`
/// through this type.
///
/// [`icon`](Self::icon), [`splash`](Self::splash),
/// [`discovery_splash`](Self::discovery_splash), and [`banner`](Self::banner)
/// carry image data as a [Data URI scheme] string, for example
/// `data:image/png;base64,BASE64_ENCODED_PNG_IMAGE_DATA`. Discord's reference
/// names `image/jpeg`, `image/png`, and `image/gif` as the supported content
/// types.
///
/// See [Discord's modify guild endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild
/// [Data URI scheme]: https://docs.discord.com/developers/reference#image-data
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildPayload<'a> {
    /// The guild's name, between 2 and 100 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The guild's voice region ID.
    ///
    /// Discord deprecated this field in favor of `channel.rtc_region`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<Cow<'a, str>>,

    /// The verification level required to join the guild.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification_level: Option<VerificationLevel>,

    /// The default message notification level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_message_notifications: Option<DefaultMessageNotificationLevel>,

    /// The explicit content filter level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explicit_content_filter: Option<ExplicitContentFilterLevel>,

    /// The ID of the AFK channel, or `None` to leave it unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub afk_channel_id: Option<ChannelId>,

    /// The AFK timeout in seconds.
    ///
    /// Discord accepts `60`, `300`, `900`, `1800`, and `3600`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub afk_timeout: Option<u64>,

    /// The guild's icon as image data.
    ///
    /// Base64 1024x1024 PNG, JPEG, or GIF image; a GIF may be animated when the
    /// guild has the `ANIMATED_ICON` feature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Cow<'a, str>>,

    /// The guild's splash as image data.
    ///
    /// Base64 16:9 PNG or JPEG image, used when the guild has the
    /// `INVITE_SPLASH` feature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub splash: Option<Cow<'a, str>>,

    /// The guild's discovery splash as image data.
    ///
    /// Base64 16:9 PNG or JPEG image, used when the guild has the
    /// `DISCOVERABLE` feature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discovery_splash: Option<Cow<'a, str>>,

    /// The guild's banner as image data.
    ///
    /// Base64 16:9 PNG or JPEG image, used when the guild has the `BANNER`
    /// feature; a GIF may be animated when the guild has the `ANIMATED_BANNER`
    /// feature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub banner: Option<Cow<'a, str>>,

    /// The ID of the channel where guild notices are posted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_channel_id: Option<ChannelId>,

    /// Notification flags for the system channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_channel_flags: Option<SystemChannelFlags>,

    /// The ID of the channel where Community guilds display rules and
    /// guidelines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules_channel_id: Option<ChannelId>,

    /// The ID of the channel where Community guild administrators and moderators
    /// receive notices from Discord.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_updates_channel_id: Option<ChannelId>,

    /// The preferred locale of a Community guild.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_locale: Option<Cow<'a, str>>,

    /// The guild's enabled features.
    ///
    /// Adding or removing `COMMUNITY` requires the `ADMINISTRATOR` permission.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<Cow<'a, [GuildFeature]>>,

    /// The guild's description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// Whether the guild's boost progress bar is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_progress_bar_enabled: Option<bool>,

    /// The ID of the channel where Community guild administrators and moderators
    /// receive safety alerts from Discord.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safety_alerts_channel_id: Option<ChannelId>,
}

/// One entry of the `PATCH /guilds/{guild.id}/channels` request body.
///
/// Only the channels to modify need to be sent, and at most one entry may
/// change `parent_id`. See [Discord's modify guild channel positions
/// endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild-channel-positions
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildChannelPosition {
    /// The channel to move.
    pub id: ChannelId,

    /// The channel's sorting position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,

    /// Whether to sync the channel's permission overwrites with its new parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_permissions: Option<bool>,

    /// The new parent category of the channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<ChannelId>,
}
