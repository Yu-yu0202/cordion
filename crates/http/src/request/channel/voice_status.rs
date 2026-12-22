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

//! Request for setting the status of a voice channel.

use std::borrow::Cow;

use cordion_model::channel::ChannelId;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::patch::Patch;
use crate::payload::channel::VoiceStatusPayload;
use crate::request::{AuditPayload, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Builds a request to set or clear a voice channel's displayed status.
    ///
    /// Call [`Request::status`] to supply text. Awaiting the request with no
    /// status set sends `null` to clear the existing status. This operation
    /// does not change any member's voice state.
    /// Discord requires `SET_VOICE_CHANNEL_STATUS`, and also `MANAGE_CHANNELS`
    /// if the bot is not connected to the channel.
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn set_voice_status(
        &self,
        channel_id: ChannelId,
    ) -> Request<
        AuditPayload<'_, VoiceStatusPayload<'_>>,
        impl RequestFn<AuditPayload<'_, VoiceStatusPayload<'_>>, Output = ()>,
    > {
        Request::new(
            AuditPayload::default(),
            async move |payload: AuditPayload<'_, VoiceStatusPayload<'_>>| {
                let route = route!(PUT, "/channels/{channel_id}/voice-status", Channel(channel_id));
                let request = self.inner.create_request_with_builder::<V>(&route, |builder| {
                    payload.audit.apply(builder).json(&payload.body)
                })?;

                self.execute_empty(route, request).await
            },
        )
    }
}

impl<'a, F> Request<AuditPayload<'a, VoiceStatusPayload<'a>>, F>
where
    F: RequestFn<AuditPayload<'a, VoiceStatusPayload<'a>>>,
{
    /// Sets the status from borrowed or owned text, up to 500 characters.
    pub fn status(mut self, status: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.status = Patch::Set(status.into());
        self
    }

    /// Clears the status by sending `null`, replacing any previously set text.
    pub fn clear_status(mut self) -> Self {
        self.payload.body.status = Patch::Null;
        self
    }
}
