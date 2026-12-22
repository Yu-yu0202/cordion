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

//! Request for following an announcement channel.

use cordion_model::channel::ChannelId;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::payload::channel::FollowChannelPayload;
use crate::request::{AuditPayload, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Forwards published messages from `channel_id` to `webhook_channel_id`.
    ///
    /// `channel_id` must identify the source announcement channel. Discord
    /// requires `MANAGE_WEBHOOKS` in the destination channel. The awaited
    /// request yields `()` on success.
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn follow_announcement_channel(
        &self,
        channel_id: ChannelId,
        webhook_channel_id: ChannelId,
    ) -> Request<
        AuditPayload<'_, FollowChannelPayload>,
        impl RequestFn<AuditPayload<'_, FollowChannelPayload>, Output = ()>,
    > {
        Request::new(
            AuditPayload::new(Default::default(), FollowChannelPayload { webhook_channel_id }),
            async move |payload: AuditPayload<FollowChannelPayload>| {
                let route = route!(POST, "/channels/{channel_id}/followers", Channel(channel_id));
                let request = self.inner.create_request_with_builder::<V>(&route, |builder| {
                    payload.audit.apply(builder).json(&payload.body)
                })?;

                self.execute_empty(route, request).await
            },
        )
    }
}
