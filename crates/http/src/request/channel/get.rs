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

//! Request for fetching a channel by ID.

use cordion_model::channel::{Channel, ChannelId};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};

impl<V: ApiVersion> HttpClient<V> {
    /// Gets a channel by its ID.
    ///
    /// # Errors
    /// The awaited request yields [`HttpError`](crate::client::error::HttpError)
    /// if it fails.
    pub fn get_channel(
        &self,
        channel_id: ChannelId,
    ) -> Request<(), impl RequestFn<(), Output = Channel>> {
        Request::new((), async move |()| {
            let route = crate::route::route!(GET, "/channels/{channel_id}", Channel(channel_id));
            let request = self.inner.create_request::<V>(&route)?;

            self.execute_json(route, request).await
        })
    }
}
