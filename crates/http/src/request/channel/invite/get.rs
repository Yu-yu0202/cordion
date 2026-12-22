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

//! Request for getting a channel's invites.

use cordion_model::channel::ChannelId;
use cordion_model::invite::Invite;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Gets the invites for a channel.
    ///
    /// # Errors
    /// The awaited request yields [`HttpError`](crate::client::error::HttpError)
    /// if it fails.
    pub fn get_channel_invites(
        &self,
        channel_id: ChannelId,
    ) -> Request<(), impl RequestFn<(), Output = Invite>> {
        Request::new((), async move |()| {
            let route = route!(GET, "/channels/{channel_id}/invites", Channel(channel_id));
            let request = self.inner.create_request::<V>(&route)?;

            self.execute_json(route, request).await
        })
    }
}
