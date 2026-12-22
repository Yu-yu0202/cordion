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

//! Request for deleting/closing a channel.

use cordion_model::channel::{Channel, ChannelId};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{AuditPayload, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Deletes a guild channel or closes a DM, returning the channel object.
    ///
    /// Deleting a guild channel is permanent. Call [`Request::reason`] on the
    /// builder to supply an audit-log reason when applicable.
    ///
    /// # Errors
    /// The awaited request yields [`HttpError`](crate::client::error::HttpError)
    /// if it fails.
    pub fn delete_channel(
        &self,
        channel_id: ChannelId,
    ) -> Request<AuditPayload<'_, ()>, impl RequestFn<AuditPayload<'_, ()>, Output = Channel>> {
        Request::new(AuditPayload::default(), async move |payload: AuditPayload<'_, ()>| {
            let route = route!(DELETE, "/channels/{channel_id}", Channel(channel_id));
            let request = self
                .inner
                .create_request_with_builder::<V>(&route, |builder| payload.audit.apply(builder))?;

            self.execute_json(route, request).await
        })
    }
}
