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

//! Request for editing a thread channel.

use std::borrow::Cow;

use cordion_model::channel::{Channel, ChannelFlags, ChannelId, ForumTagId};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::patch::Patch;
use crate::payload::channel::modify::ModifyThreadChannelPayload;
use crate::request::{AuditPayload, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Edits a thread channel.
    ///
    /// With no options set, the builder sends `{}` and Discord applies its
    /// defaults. The awaited request returns a [`Channel`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::channel::{Channel, ChannelId};
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId) -> Result<Channel, HttpError> {
    /// client
    ///     .modify_thread_channel(channel_id)
    ///     .name("Release notes")
    ///     .archived(false)
    ///     .auto_archive_duration(1440)
    ///     .reason("Reopen the thread")
    ///     .await
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn modify_thread_channel<'a>(
        &'a self,
        channel_id: ChannelId,
    ) -> Request<
        AuditPayload<'a, ModifyThreadChannelPayload<'a>>,
        impl RequestFn<AuditPayload<'a, ModifyThreadChannelPayload<'a>>, Output = Channel> + 'a,
    > {
        Request::new(
            AuditPayload::default(),
            async move |payload: AuditPayload<'a, ModifyThreadChannelPayload<'a>>| {
                let route = route!(PATCH, "/channels/{channel_id}", Channel(channel_id));
                let request = self.inner.create_request_with_builder::<V>(&route, |builder| {
                    payload.audit.apply(builder).json(&payload.body)
                })?;

                self.execute_json(route, request).await
            },
        )
    }
}

impl<'a, F> Request<AuditPayload<'a, ModifyThreadChannelPayload<'a>>, F>
where
    F: RequestFn<AuditPayload<'a, ModifyThreadChannelPayload<'a>>>,
{
    /// Sets the thread's name, between 1 and 100 characters.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.name = Some(name.into());
        self
    }

    /// Sets whether the thread is archived; `false` unarchives it.
    pub const fn archived(mut self, archived: bool) -> Self {
        self.payload.body.archived = Some(archived);
        self
    }

    /// Sets the thread's auto-archive duration in minutes.
    ///
    /// Discord accepts `60`, `1440`, `4320`, and `10080` (1 hour, 1 day, 3 days,
    /// and 7 days).
    pub const fn auto_archive_duration(mut self, duration: u16) -> Self {
        self.payload.body.auto_archive_duration = Some(duration);
        self
    }

    /// Sets whether the thread is locked.
    ///
    /// Only users with
    /// [`MANAGE_THREADS`](cordion_model::permission::Permission::MANAGE_THREADS)
    /// can unarchive a locked thread.
    pub const fn locked(mut self, locked: bool) -> Self {
        self.payload.body.locked = Some(locked);
        self
    }

    /// Sets whether non-moderators can add other non-moderators to the thread.
    ///
    /// Only meaningful for private threads.
    pub const fn invitable(mut self, invitable: bool) -> Self {
        self.payload.body.invitable = Some(invitable);
        self
    }

    /// Sets how many seconds a user must wait before sending another message in
    /// the thread, from 0 through 21600.
    ///
    /// Bots and users with
    /// [`BYPASS_SLOWMODE`](cordion_model::permission::Permission::BYPASS_SLOWMODE)
    /// are unaffected.
    pub const fn rate_limit_per_user(mut self, seconds: u64) -> Self {
        self.payload.body.rate_limit_per_user = Patch::Set(seconds);
        self
    }

    /// Clears the thread's slowmode delay by sending `null`.
    pub const fn clear_rate_limit_per_user(mut self) -> Self {
        self.payload.body.rate_limit_per_user = Patch::Null;
        self
    }

    /// Sets the thread's flags.
    ///
    /// `PINNED` can only be set on threads in forum and media channels.
    pub const fn flags(mut self, flags: ChannelFlags) -> Self {
        self.payload.body.flags = Some(flags);
        self
    }

    /// Sets the IDs of the tags applied to the thread, up to five.
    pub fn tags(mut self, tags: impl Into<Cow<'a, [ForumTagId]>>) -> Self {
        self.payload.body.applied_tags = Some(tags.into());
        self
    }
}
