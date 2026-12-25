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

//! Request for getting the users who reacted to a message.

use cordion_model::channel::ChannelId;
use cordion_model::event::gateway::ReactionType;
use cordion_model::message::MessageId;
use cordion_model::user::{User, UserId};
use serde::Serialize;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::channel::message::reaction::ReactionEmoji;
use crate::request::{Request, RequestFn};

/// Query parameters for retrieving users who reacted to a message.
///
/// `kind` defaults to [`ReactionType::NORMAL`] and `limit` defaults to 25 when
/// unset.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct GetReactionsOptions {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    kind: Option<ReactionType>,

    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<UserId>,

    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u8>,
}

impl<V: ApiVersion> HttpClient<V> {
    /// Gets the users who reacted to a message.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_http::request::channel::message::reaction::ReactionEmoji;
    /// use cordion_model::channel::ChannelId;
    /// use cordion_model::message::MessageId;
    /// use cordion_model::user::User;
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, message_id: MessageId) -> Result<Vec<User>, HttpError> {
    /// let emoji = ReactionEmoji::unicode("👍");
    /// client.get_reactions(channel_id, message_id, emoji).await
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn get_reactions<'a>(
        &'a self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: ReactionEmoji<'a>,
    ) -> Request<GetReactionsOptions, impl RequestFn<GetReactionsOptions, Output = Vec<User>> + 'a>
    {
        Request::new(GetReactionsOptions::default(), async move |options| {
            let emoji = emoji.url_encode();

            let route = crate::route::route!(
                GET,
                "/channels/{channel_id}/messages/{message_id}/reactions/{emoji}",
                Channel(channel_id)
            );

            let request = self
                .inner
                .create_request_with_builder::<V>(&route, |builder| builder.query(&options))?;

            self.execute_json(route, request).await
        })
    }
}

impl<F> Request<GetReactionsOptions, F>
where
    F: RequestFn<GetReactionsOptions>,
{
    /// Sets the reaction type to filter by.
    /// Discord defaults to [`ReactionType::NORMAL`] when unset.
    pub const fn kind(mut self, kind: ReactionType) -> Self {
        self.payload.kind = Some(kind);
        self
    }

    /// Sets the user ID after which to list reacting users.
    pub const fn after(mut self, user_id: UserId) -> Self {
        self.payload.after = Some(user_id);
        self
    }

    /// Sets the maximum number of users to return, between 1 and 100.
    /// Discord defaults to 25 when unset.
    pub const fn limit(mut self, limit: u8) -> Self {
        self.payload.limit = Some(limit);
        self
    }
}
