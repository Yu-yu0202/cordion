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

//! Request for getting the voters for a poll answer.

use cordion_model::channel::ChannelId;
use cordion_model::message::{MessageId, PollAnswerVoters};
use cordion_model::user::UserId;
use serde::Serialize;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};
use crate::route::route;

/// Query parameters for retrieving users who voted for a poll answer.
///
/// `limit` defaults to 25 when unset. `after` has no default; pass the
/// [`UserId`] of the last returned user to request the next page.
#[derive(Copy, Clone, Default, Debug, Serialize)]
pub struct GetAnswerVotesOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<UserId>,

    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u8>,
}

impl<V: ApiVersion> HttpClient<V> {
    /// Gets the users who voted for a specific answer in a poll.
    ///
    /// The awaited request returns [`PollAnswerVoters`]. Use the builder's
    /// `after` and `limit` methods to paginate through the users.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::channel::ChannelId;
    /// use cordion_model::message::{MessageId, PollAnswerVoters};
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, message_id: MessageId, answer_id: u32) -> Result<PollAnswerVoters, HttpError> {
    /// client.get_answer_votes(channel_id, message_id, answer_id).await
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn get_answer_votes(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        answer_id: u32,
    ) -> Request<
        GetAnswerVotesOptions,
        impl RequestFn<GetAnswerVotesOptions, Output = PollAnswerVoters>,
    > {
        Request::new(
            GetAnswerVotesOptions::default(),
            async move |options: GetAnswerVotesOptions| {
                let route = route!(
                    GET,
                    "/channels/{channel_id}/polls/{message_id}/answers/{answer_id}",
                    Channel(channel_id)
                );

                let request = self
                    .inner
                    .create_request_with_builder::<V>(&route, |builder| builder.query(&options))?;

                self.execute_json(route, request).await
            },
        )
    }
}

impl<F> Request<GetAnswerVotesOptions, F>
where
    F: RequestFn<GetAnswerVotesOptions>,
{
    /// Sets the user ID after which to list voters.
    pub const fn after(mut self, after: UserId) -> Self {
        self.payload.after = Some(after);
        self
    }

    /// Sets the maximum number of users to return, between 1 and 100.
    /// Discord defaults to 25 when unset.
    pub const fn limit(mut self, limit: u8) -> Self {
        self.payload.limit = Some(limit);
        self
    }
}
