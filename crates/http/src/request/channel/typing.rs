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

//! Request for triggering typing indicator in a channel.

use cordion_model::channel::ChannelId;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Triggers typing indicator in a channel.
    ///
    /// This indicator expires after 10 seconds, so you need to call this endpoint every 10 seconds to keep the typing indicator active.
    ///
    /// # Errors
    /// The awaited request yields [`HttpError`](crate::client::error::HttpError)
    /// if it fails.
    pub fn trigger_typing(
        &self,
        channel_id: ChannelId,
    ) -> Request<(), impl RequestFn<(), Output = ()>> {
        Request::new((), async move |()| {
            let route = route!(POST, "/channels/{channel_id}/typing", Channel(channel_id));
            let request = self.inner.create_request::<V>(&route)?;

            self.execute_empty(route, request).await
        })
    }
}
