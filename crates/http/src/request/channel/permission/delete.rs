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

//! Request for deleting a channel's permission.

use cordion_model::channel::{ChannelId, OverwriteId};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{AuditOptions, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Deletes a channel's permission overwrite.
    ///
    /// # Error
    /// The awaited request yields [`HttpError`](crate::client::error::HttpError)
    /// if it fails.
    pub fn delete_channel_permission(
        &self,
        channel_id: ChannelId,
        overwrite_id: OverwriteId,
    ) -> Request<AuditOptions<'_>, impl RequestFn<AuditOptions<'_>, Output = ()>> {
        Request::new(AuditOptions::default(), async move |payload: AuditOptions<'_>| {
            let route = route!(
                DELETE,
                "/channels/{channel_id}/permissions/{overwrite_id}",
                Channel(channel_id)
            );
            let request = self
                .inner
                .create_request_with_builder::<V>(&route, |builder| payload.apply(builder))?;

            self.execute_empty(route, request).await
        })
    }
}
