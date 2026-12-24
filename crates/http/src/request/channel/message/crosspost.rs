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

//! Request for crossposting a message to following channels.

use cordion_model::channel::ChannelId;
use cordion_model::message::{Message, MessageId};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Crossposts a message in an announcement channel to following channels.
    ///
    /// Discord requires `SEND_MESSAGES` if the current user sent the message,
    /// or `MANAGE_MESSAGES` for messages sent by others. The awaited request
    /// returns the updated [`Message`].
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn crosspost_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Request<(), impl RequestFn<(), Output = Message>> {
        Request::new((), async move |()| {
            let route = route!(
                POST,
                "/channels/{channel_id}/messages/{message_id}/crosspost",
                Channel(channel_id)
            );

            let request = self.inner.create_request::<V>(&route)?;

            self.execute_json(route, request).await
        })
    }
}
