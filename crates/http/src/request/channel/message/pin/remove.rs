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

//! Request for unpinning a message.

use cordion_model::channel::ChannelId;
use cordion_model::message::MessageId;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{AuditOptions, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Unpins a message in a channel.
    ///
    /// Requires the `PIN_MESSAGES` permission. Call [`Request::reason`] on the
    /// builder to supply an audit-log reason when applicable. The awaited
    /// request yields `()` on success.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::channel::ChannelId;
    /// use cordion_model::message::MessageId;
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, message_id: MessageId) -> Result<(), HttpError> {
    /// client.unpin_message(channel_id, message_id).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn unpin_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Request<AuditOptions<'_>, impl RequestFn<AuditOptions<'_>, Output = ()>> {
        Request::new(AuditOptions::default(), async move |audit: AuditOptions<'_>| {
            let route = route!(
                DELETE,
                "/channels/{channel_id}/messages/pins/{message_id}",
                Channel(channel_id)
            );

            let request = self
                .inner
                .create_request_with_builder::<V>(&route, |builder| audit.apply(builder))?;

            self.execute_empty(route, request).await
        })
    }
}
