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

//! Request for creating a reaction on a message.

use cordion_model::channel::ChannelId;
use cordion_model::message::MessageId;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::channel::message::reaction::ReactionEmoji;
use crate::request::{Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Adds a reaction to a message.
    ///
    /// Requires `READ_MESSAGE_HISTORY`, and also `ADD_REACTIONS` when nobody
    /// else has reacted to the message with this emoji.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_http::request::channel::message::reaction::ReactionEmoji;
    /// use cordion_model::channel::ChannelId;
    /// use cordion_model::message::MessageId;
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, message_id: MessageId) -> Result<(), HttpError> {
    /// let emoji = ReactionEmoji::unicode("👍");
    /// client.create_reaction(channel_id, message_id, emoji).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn create_reaction<'a>(
        &'a self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: ReactionEmoji<'a>,
    ) -> Request<(), impl RequestFn<(), Output = ()> + 'a> {
        Request::new((), async move |()| {
            let emoji = emoji.url_encode();

            let route = route!(
                PUT,
                "/channels/{channel_id}/messages/{message_id}/reactions/{emoji}/@me",
                Channel(channel_id)
            );

            let request = self.inner.create_request::<V>(&route)?;

            self.execute_empty(route, request).await
        })
    }
}
