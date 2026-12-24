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

//! Requests for fetching messages from a channel.

use cordion_model::channel::ChannelId;
use cordion_model::message::{Message, MessageId};
use serde::Serialize;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};
use crate::route::route;

/// The position from which to retrieve messages.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageCursor {
    /// Messages before the specified message.
    Before(MessageId),
    /// Messages after the specified message.
    After(MessageId),
    /// Messages around the specified message.
    Around(MessageId),
}

/// Query parameters for retrieving channel messages.
///
/// `limit` defaults to 50 when unset. Only one cursor can be present at a
/// time.
#[derive(Clone, Copy, Default, Debug, Serialize)]
pub struct GetChannelMessagesOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u8>,

    #[serde(flatten)]
    cursor: Option<MessageCursor>,
}

impl<V: ApiVersion> HttpClient<V> {
    /// Gets a message by its ID.
    ///
    /// On a guild channel this requires `VIEW_CHANNEL` and
    /// `READ_MESSAGE_HISTORY`. A voice channel also requires `CONNECT`.
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn get_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Request<(), impl RequestFn<(), Output = Message>> {
        Request::new((), async move |()| {
            let route =
                route!(GET, "/channels/{channel_id}/messages/{message_id}", Channel(channel_id));
            let request = self.inner.create_request::<V>(&route)?;

            self.execute_json(route, request).await
        })
    }

    /// Gets messages from a channel, newest first.
    ///
    /// On a guild channel this requires `VIEW_CHANNEL` and a voice channel
    /// also requires `CONNECT`. Without `READ_MESSAGE_HISTORY`, no messages
    /// are returned.
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn get_channel_messages(
        &self,
        channel_id: ChannelId,
    ) -> Request<
        GetChannelMessagesOptions,
        impl RequestFn<GetChannelMessagesOptions, Output = Vec<Message>>,
    > {
        Request::new(
            GetChannelMessagesOptions::default(),
            async move |payload: GetChannelMessagesOptions| {
                let route = route!(GET, "/channels/{channel_id}/messages", Channel(channel_id));
                let request = self
                    .inner
                    .create_request_with_builder::<V>(&route, |builder| builder.query(&payload))?;

                self.execute_json(route, request).await
            },
        )
    }
}

impl<F> Request<GetChannelMessagesOptions, F>
where
    F: RequestFn<GetChannelMessagesOptions>,
{
    /// Sets the maximum number of messages to return, between 1 and 100.
    /// Discord defaults to 50 when unset.
    pub const fn limit(mut self, limit: u8) -> Self {
        self.payload.limit = Some(limit);
        self
    }

    /// Sets the cursor to messages after the specified message, replacing any
    /// other cursor.
    pub const fn after(mut self, message_id: MessageId) -> Self {
        self.payload.cursor = Some(MessageCursor::After(message_id));
        self
    }

    /// Sets the cursor to messages around the specified message, replacing any
    /// other cursor.
    pub const fn around(mut self, message_id: MessageId) -> Self {
        self.payload.cursor = Some(MessageCursor::Around(message_id));
        self
    }

    /// Sets the cursor to messages before the specified message, replacing any
    /// other cursor.
    pub const fn before(mut self, message_id: MessageId) -> Self {
        self.payload.cursor = Some(MessageCursor::Before(message_id));
        self
    }
}
