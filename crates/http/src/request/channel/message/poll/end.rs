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

//! Request for ending a poll.

use cordion_model::channel::ChannelId;
use cordion_model::message::{Message, MessageId};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Ends a poll in a channel.
    ///
    /// Only the poll's author can end it. The awaited request returns the
    /// updated [`Message`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::channel::ChannelId;
    /// use cordion_model::message::{Message, MessageId};
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, message_id: MessageId) -> Result<Message, HttpError> {
    /// client.end_poll(channel_id, message_id).await
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn end_poll(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Request<(), impl RequestFn<(), Output = Message>> {
        Request::new((), async move |()| {
            let route = route!(
                POST,
                "/channels/{channel_id}/polls/{message_id}/expire",
                Channel(channel_id)
            );

            let request = self.inner.create_request::<V>(&route)?;

            self.execute_json(route, request).await
        })
    }
}
