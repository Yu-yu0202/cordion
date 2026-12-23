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

//! Request for editing a guild channel.

use std::borrow::Cow;

use cordion_model::channel::{
    Channel, ChannelFlags, ChannelId, ChannelType, DefaultReaction, ForumLayout, ForumTag,
    Overwrite, SortOrderMode, VideoQualityMode,
};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::patch::Patch;
use crate::payload::channel::modify::ModifyGuildChannelPayload;
use crate::request::{AuditPayload, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Edits a guild channel.
    ///
    /// With no options set, the builder sends `{}` and Discord applies its
    /// defaults. The awaited request returns a [`Channel`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::channel::{
    ///     Channel, ChannelId, Overwrite, OverwriteId, OverwriteType,
    /// };
    /// use cordion_model::permission::Permission;
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId) -> Result<Channel, HttpError> {
    /// let overwrites = [Overwrite {
    ///     id: OverwriteId::new(123),
    ///     kind: OverwriteType::ROLE,
    ///     allow: Permission::VIEW_CHANNEL,
    ///     deny: Permission::SEND_MESSAGES,
    /// }];
    /// client
    ///     .modify_guild_channel(channel_id)
    ///     .name("announcements")
    ///     .topic("Server news")
    ///     .permission_overwrites(overwrites.as_slice())
    ///     .reason("Rename and update the channel")
    ///     .await
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn modify_guild_channel<'a>(
        &'a self,
        channel_id: ChannelId,
    ) -> Request<
        AuditPayload<'a, ModifyGuildChannelPayload<'a>>,
        impl RequestFn<AuditPayload<'a, ModifyGuildChannelPayload<'a>>, Output = Channel> + 'a,
    > {
        Request::new(
            AuditPayload::default(),
            async move |payload: AuditPayload<'a, ModifyGuildChannelPayload<'a>>| {
                let route = route!(PATCH, "/channels/{channel_id}", Channel(channel_id));
                let request = self.inner.create_request_with_builder::<V>(&route, |builder| {
                    payload.audit.apply(builder).json(&payload.body)
                })?;

                self.execute_json(route, request).await
            },
        )
    }
}

impl<'a, F> Request<AuditPayload<'a, ModifyGuildChannelPayload<'a>>, F>
where
    F: RequestFn<AuditPayload<'a, ModifyGuildChannelPayload<'a>>>,
{
    /// Sets the channel's name, between 1 and 100 characters.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.name = Some(name.into());
        self
    }

    /// Sets the channel's type.
    ///
    /// Discord only allows converting between [`ChannelType::GUILD_TEXT`] and
    /// [`ChannelType::GUILD_ANNOUNCEMENT`] and only in guilds with the `NEWS`
    /// feature.
    pub const fn kind(mut self, kind: ChannelType) -> Self {
        self.payload.body.kind = Some(kind);
        self
    }

    /// Sets the channel's sorting position.
    pub const fn position(mut self, position: i32) -> Self {
        self.payload.body.position = Patch::Set(position);
        self
    }

    /// Clears the channel's sorting position by sending `null`.
    pub const fn clear_position(mut self) -> Self {
        self.payload.body.position = Patch::Null;
        self
    }

    /// Sets the channel's topic.
    ///
    /// Up to 1024 characters, or up to 4096 for `GUILD_FORUM` and `GUILD_MEDIA`
    /// channels.
    pub fn topic(mut self, topic: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.topic = Patch::Set(topic.into());
        self
    }

    /// Clears the channel's topic by sending `null`.
    pub fn clear_topic(mut self) -> Self {
        self.payload.body.topic = Patch::Null;
        self
    }

    /// Sets whether the channel is age-restricted.
    pub const fn nsfw(mut self, nsfw: bool) -> Self {
        self.payload.body.nsfw = Patch::Set(nsfw);
        self
    }

    /// Clears the age-restricted setting by sending `null`.
    pub const fn clear_nsfw(mut self) -> Self {
        self.payload.body.nsfw = Patch::Null;
        self
    }

    /// Sets how many seconds a user must wait before sending another message,
    /// from 0 through 21600.
    ///
    /// Bots and users with
    /// [`BYPASS_SLOWMODE`](cordion_model::permission::Permission::BYPASS_SLOWMODE)
    /// are unaffected.
    pub const fn rate_limit_per_user(mut self, seconds: u64) -> Self {
        self.payload.body.rate_limit_per_user = Patch::Set(seconds);
        self
    }

    /// Clears the slowmode delay by sending `null`.
    pub const fn clear_rate_limit_per_user(mut self) -> Self {
        self.payload.body.rate_limit_per_user = Patch::Null;
        self
    }

    /// Sets the bitrate of a voice or stage channel in bits per second, at least
    /// 8000.
    pub const fn bitrate(mut self, bitrate: u64) -> Self {
        self.payload.body.bitrate = Patch::Set(bitrate);
        self
    }

    /// Clears the bitrate by sending `null`.
    pub const fn clear_bitrate(mut self) -> Self {
        self.payload.body.bitrate = Patch::Null;
        self
    }

    /// Sets the user limit of a voice or stage channel, where `0` means no
    /// limit.
    pub const fn user_limit(mut self, limit: u64) -> Self {
        self.payload.body.user_limit = Patch::Set(limit);
        self
    }

    /// Clears the user limit by sending `null`.
    pub const fn clear_user_limit(mut self) -> Self {
        self.payload.body.user_limit = Patch::Null;
        self
    }

    /// Sets the channel's permission overwrites for roles and members.
    pub fn permission_overwrites(mut self, overwrites: impl Into<Cow<'a, [Overwrite]>>) -> Self {
        self.payload.body.permission_overwrites = Patch::Set(overwrites.into());
        self
    }

    /// Clears the permission overwrites by sending `null`.
    pub fn clear_permission_overwrites(mut self) -> Self {
        self.payload.body.permission_overwrites = Patch::Null;
        self
    }

    /// Sets the ID of the channel's parent category.
    pub const fn parent_id(mut self, parent: ChannelId) -> Self {
        self.payload.body.parent_id = Patch::Set(parent);
        self
    }

    /// Clears the parent category by sending `null`.
    pub const fn clear_parent_id(mut self) -> Self {
        self.payload.body.parent_id = Patch::Null;
        self
    }

    /// Sets the voice region ID of a voice or stage channel.
    pub fn rtc_region(mut self, region: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.rtc_region = Patch::Set(region.into());
        self
    }

    /// Clears the voice region override by sending `null`.
    pub fn clear_rtc_region(mut self) -> Self {
        self.payload.body.rtc_region = Patch::Null;
        self
    }

    /// Sets the camera video quality mode of a voice or stage channel.
    pub const fn video_quality_mode(mut self, mode: VideoQualityMode) -> Self {
        self.payload.body.video_quality_mode = Patch::Set(mode);
        self
    }

    /// Clears the video quality mode by sending `null`.
    pub const fn clear_video_quality_mode(mut self) -> Self {
        self.payload.body.video_quality_mode = Patch::Null;
        self
    }

    /// Sets the default auto-archive duration in minutes used for new threads
    /// in the channel.
    ///
    /// Discord accepts `60`, `1440`, `4320`, and `10080`.
    pub const fn default_auto_archive_duration(mut self, duration: u16) -> Self {
        self.payload.body.default_auto_archive_duration = Patch::Set(duration);
        self
    }

    /// Clears the default auto-archive duration by sending `null`.
    pub const fn clear_default_auto_archive_duration(mut self) -> Self {
        self.payload.body.default_auto_archive_duration = Patch::Null;
        self
    }

    /// Sets the channel's flags.
    pub const fn flags(mut self, flags: ChannelFlags) -> Self {
        self.payload.body.flags = Some(flags);
        self
    }

    /// Sets the tags available in a `GUILD_FORUM` or `GUILD_MEDIA` channel, up
    /// to 20.
    pub fn available_tags(mut self, tags: impl Into<Cow<'a, [ForumTag]>>) -> Self {
        self.payload.body.available_tags = Some(tags.into());
        self
    }

    /// Sets the default reaction emoji for new `GUILD_FORUM` or `GUILD_MEDIA`
    /// threads.
    pub fn default_reaction_emoji(mut self, emoji: impl Into<Cow<'a, DefaultReaction>>) -> Self {
        self.payload.body.default_reaction_emoji = Patch::Set(emoji.into());
        self
    }

    /// Clears the default reaction emoji by sending `null`.
    pub fn clear_default_reaction_emoji(mut self) -> Self {
        self.payload.body.default_reaction_emoji = Patch::Null;
        self
    }

    /// Sets the initial slowmode duration in seconds copied to new threads in
    /// the channel.
    pub const fn default_slowmode(mut self, seconds: u64) -> Self {
        self.payload.body.default_thread_rate_limit_per_user = Some(seconds);
        self
    }

    /// Sets the default sort order of posts in a `GUILD_FORUM` or `GUILD_MEDIA`
    /// channel.
    pub const fn default_sort_order(mut self, order: SortOrderMode) -> Self {
        self.payload.body.default_sort_order = Patch::Set(order);
        self
    }

    /// Clears the default sort order by sending `null`.
    pub const fn clear_default_sort_order(mut self) -> Self {
        self.payload.body.default_sort_order = Patch::Null;
        self
    }

    /// Sets the default layout of posts in a `GUILD_FORUM` channel.
    pub const fn default_forum_layout(mut self, layout: ForumLayout) -> Self {
        self.payload.body.default_forum_layout = Some(layout);
        self
    }
}
