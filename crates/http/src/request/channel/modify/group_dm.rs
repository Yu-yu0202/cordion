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

//! Request for editing a group DM channel.

use std::borrow::Cow;

use cordion_model::channel::{Channel, ChannelId};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::payload::channel::modify::ModifyGroupDmChannelPayload;
use crate::request::{AuditPayload, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Edits a group DM channel.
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
    ///     .modify_group_dm_channel(channel_id)
    ///     .name("Weekly planning")
    ///     .icon("data:image/png;base64,iVBORw0KGgo=")
    ///     .reason("Rename the group DM")
    ///     .await
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn modify_group_dm_channel<'a>(
        &'a self,
        channel_id: ChannelId,
    ) -> Request<
        AuditPayload<'a, ModifyGroupDmChannelPayload<'a>>,
        impl RequestFn<AuditPayload<'a, ModifyGroupDmChannelPayload<'a>>, Output = Channel> + 'a,
    > {
        Request::new(
            AuditPayload::default(),
            async move |payload: AuditPayload<'a, ModifyGroupDmChannelPayload<'a>>| {
                let route = route!(PATCH, "/channels/{channel_id}", Channel(channel_id));
                let request = self.inner.create_request_with_builder::<V>(&route, |builder| {
                    payload.audit.apply(builder).json(&payload.body)
                })?;

                self.execute_json(route, request).await
            },
        )
    }
}

impl<'a, F> Request<AuditPayload<'a, ModifyGroupDmChannelPayload<'a>>, F>
where
    F: RequestFn<AuditPayload<'a, ModifyGroupDmChannelPayload<'a>>>,
{
    /// Sets the group DM's name, between 1 and 100 characters.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.name = Some(name.into());
        self
    }

    /// Sets the group DM's icon from base64-encoded image data.
    pub fn icon(mut self, icon: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.icon = Some(icon.into());
        self
    }
}
