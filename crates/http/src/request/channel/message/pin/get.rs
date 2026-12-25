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

//! Request for getting pinned messages in a channel.

use std::time::SystemTime;

use cordion_model::channel::ChannelId;
use cordion_model::message::GetChannelPinsResponse;
use serde::Serialize;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};
use crate::route::route;

/// Query parameters for retrieving pinned messages.
///
/// `limit` defaults to 50 when unset. `before` has no default; pass the
/// [`pinned_at`](cordion_model::message::MessagePin::pinned_at) of the last
/// returned pin to request the next page.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct GetChannelPinsOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u8>,

    #[serde(
        with = "cordion_model::timestamp::option",
        skip_serializing_if = "Option::is_none"
    )]
    before: Option<SystemTime>,
}

impl<V: ApiVersion> HttpClient<V> {
    /// Gets the pins in a channel.
    ///
    /// Requires the `VIEW_CHANNEL` permission. If the current user is missing
    /// `READ_MESSAGE_HISTORY`, no pins are returned.
    ///
    /// The awaited request returns a [`GetChannelPinsResponse`]. Use the
    /// builder's `limit` and `before` methods to paginate through the pins.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::channel::ChannelId;
    /// use cordion_model::message::GetChannelPinsResponse;
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId) -> Result<GetChannelPinsResponse, HttpError> {
    /// client.get_channel_pins(channel_id).await
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn get_channel_pins(
        &self,
        channel_id: ChannelId,
    ) -> Request<
        GetChannelPinsOptions,
        impl RequestFn<GetChannelPinsOptions, Output = GetChannelPinsResponse>,
    > {
        Request::new(
            GetChannelPinsOptions::default(),
            async move |payload: GetChannelPinsOptions| {
                let route =
                    route!(GET, "/channels/{channel_id}/messages/pins", Channel(channel_id));
                let request = self
                    .inner
                    .create_request_with_builder::<V>(&route, |builder| builder.query(&payload))?;

                self.execute_json(route, request).await
            },
        )
    }
}

impl<F> Request<GetChannelPinsOptions, F>
where
    F: RequestFn<GetChannelPinsOptions>,
{
    /// Sets the maximum number of pins to return, between 1 and 50.
    /// Discord defaults to 50 when unset.
    pub const fn limit(mut self, limit: u8) -> Self {
        self.payload.limit = Some(limit);
        self
    }

    /// Limits the response to messages pinned before the given timestamp.
    ///
    /// Pass the [`pinned_at`](cordion_model::message::MessagePin::pinned_at)
    /// of the last returned pin to retrieve the next page.
    pub const fn before(mut self, before: SystemTime) -> Self {
        self.payload.before = Some(before);
        self
    }
}
