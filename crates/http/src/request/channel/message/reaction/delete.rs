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

//! Requests for deleting reactions from messages.

use cordion_model::channel::ChannelId;
use cordion_model::message::MessageId;
use cordion_model::user::UserId;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::channel::message::reaction::ReactionEmoji;
use crate::request::{Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Removes the authenticated user's reaction from a message.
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
    /// client.delete_own_reaction(channel_id, message_id, emoji).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn delete_own_reaction<'a>(
        &'a self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: ReactionEmoji<'a>,
    ) -> Request<(), impl RequestFn<(), Output = ()> + 'a> {
        Request::new((), async move |()| {
            let emoji = emoji.url_encode();

            let route = route!(
                DELETE,
                "/channels/{channel_id}/messages/{message_id}/reactions/{emoji}/@me",
                Channel(channel_id)
            );

            let request = self.inner.create_request::<V>(&route)?;

            self.execute_empty(route, request).await
        })
    }

    /// Removes a specific user's reaction from a message.
    ///
    /// Requires `MANAGE_MESSAGES`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_http::request::channel::message::reaction::ReactionEmoji;
    /// use cordion_model::channel::ChannelId;
    /// use cordion_model::message::MessageId;
    /// use cordion_model::user::UserId;
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, message_id: MessageId, user_id: UserId) -> Result<(), HttpError> {
    /// let emoji = ReactionEmoji::unicode("👍");
    /// client.delete_user_reaction(channel_id, message_id, user_id, emoji).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn delete_user_reaction<'a>(
        &'a self,
        channel_id: ChannelId,
        message_id: MessageId,
        user_id: UserId,
        emoji: ReactionEmoji<'a>,
    ) -> Request<(), impl RequestFn<(), Output = ()> + 'a> {
        Request::new((), async move |()| {
            let emoji = emoji.url_encode();

            let route = route!(
                DELETE,
                "/channels/{channel_id}/messages/{message_id}/reactions/{emoji}/{user_id}",
                Channel(channel_id)
            );

            let request = self.inner.create_request::<V>(&route)?;

            self.execute_empty(route, request).await
        })
    }

    /// Removes all reactions from a message.
    ///
    /// Requires `MANAGE_MESSAGES`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::channel::ChannelId;
    /// use cordion_model::message::MessageId;
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, message_id: MessageId) -> Result<(), HttpError> {
    /// client.delete_all_reactions(channel_id, message_id).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn delete_all_reactions<'a>(
        &'a self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Request<(), impl RequestFn<(), Output = ()> + 'a> {
        Request::new((), async move |()| {
            let route = route!(
                DELETE,
                "/channels/{channel_id}/messages/{message_id}/reactions",
                Channel(channel_id)
            );

            let request = self.inner.create_request::<V>(&route)?;

            self.execute_empty(route, request).await
        })
    }

    /// Removes all reactions for a specific emoji from a message.
    ///
    /// Requires `MANAGE_MESSAGES`.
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
    /// client.delete_all_reactions_for_emoji(channel_id, message_id, emoji).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn delete_all_reactions_for_emoji<'a>(
        &'a self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: ReactionEmoji<'a>,
    ) -> Request<(), impl RequestFn<(), Output = ()> + 'a> {
        Request::new((), async move |()| {
            let emoji = emoji.url_encode();

            let route = route!(
                DELETE,
                "/channels/{channel_id}/messages/{message_id}/reactions/{emoji}",
                Channel(channel_id)
            );

            let request = self.inner.create_request::<V>(&route)?;

            self.execute_empty(route, request).await
        })
    }
}
