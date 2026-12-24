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

//! Requests for deleting messages from a channel.

use std::borrow::Cow;
use std::time::SystemTime;

use cordion_model::channel::ChannelId;
use cordion_model::message::MessageId;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::payload::message::BulkDeleteMessagesPayload;
use crate::request::{AuditOptions, AuditPayload, Request, RequestFn};
use crate::route::{RoutePartition, route};

impl<V: ApiVersion> HttpClient<V> {
    /// Deletes a message from a channel.
    ///
    /// In a guild channel, deleting a message sent by another user requires
    /// `MANAGE_MESSAGES`. Call [`Request::reason`] on the builder to supply an
    /// audit-log reason when applicable.
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn delete_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Request<AuditOptions<'_>, impl RequestFn<AuditOptions<'_>, Output = ()>> {
        Request::new(AuditOptions::default(), async move |audit: AuditOptions<'_>| {
            let route =
                route!(DELETE, "/channels/{channel_id}/messages/{message_id}", Channel(channel_id));
            let request = self
                .inner
                .create_request_with_builder::<V>(&route, |builder| audit.apply(builder))?;

            self.execute_with_partition(route, request, || {
                RoutePartition::delete_message(message_id, SystemTime::now())
            })
            .await
            .map(|_| ())
        })
    }

    /// Deletes multiple messages from a channel.
    ///
    /// Discord accepts 2 to 100 distinct messages younger than two weeks.
    /// This endpoint operates only on guild channels and requires
    /// `MANAGE_MESSAGES`. Call [`Request::reason`] on the builder to supply an
    /// audit-log reason.
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn bulk_delete_messages<'a>(
        &'a self,
        channel_id: ChannelId,
        messages: impl Into<Cow<'a, [MessageId]>>,
    ) -> Request<
        AuditPayload<'a, BulkDeleteMessagesPayload<'a>>,
        impl RequestFn<AuditPayload<'a, BulkDeleteMessagesPayload<'a>>, Output = ()>,
    > {
        Request::new(
            AuditPayload::new(
                AuditOptions::default(),
                BulkDeleteMessagesPayload { messages: messages.into() },
            ),
            async move |payload: AuditPayload<'a, BulkDeleteMessagesPayload<'a>>| {
                let route = route!(
                    POST,
                    "/channels/{channel_id}/messages/bulk-delete",
                    Channel(channel_id)
                );

                let request = self.inner.create_request_with_builder::<V>(&route, |builder| {
                    payload.audit.apply(builder.json(&payload.body))
                })?;

                self.execute_empty(route, request).await
            },
        )
    }
}
