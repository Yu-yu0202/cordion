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

//! Request for creating a channel invite.

use std::borrow::Cow;

use cordion_model::application::ApplicationId;
use cordion_model::channel::ChannelId;
use cordion_model::invite::{Invite, InviteTargetType};
use cordion_model::role::RoleId;
use cordion_model::user::UserId;

use crate::client::version::ApiVersion;
use crate::client::{HttpClient, MultipartRequest};
use crate::multipart::Upload;
use crate::multipart::form::MultipartForm;
use crate::payload::invite::CreateChannelInvitePayload;
use crate::request::{AuditPayload, Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Creates an invite for a guild channel.
    ///
    /// With no options set, the builder sends `{}` and Discord applies its
    /// defaults. The awaited request returns an [`Invite`]. Use
    /// [`Request::target_user_ids`] for a JSON list of target users or
    /// [`Request::target_user_ids_from_file`] for a CSV upload. Setting either
    /// one replaces the other in the builder.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::{channel::ChannelId, invite::Invite, user::UserId};
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, user_id: UserId) -> Result<Invite, HttpError> {
    /// let users = [user_id];
    /// client
    ///     .create_channel_invite(channel_id)
    ///     .max_age(3600)
    ///     .target_user_ids(users.as_slice())
    ///     .reason("Invite an event participant")
    ///     .await
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn create_channel_invite<'a>(
        &'a self,
        channel_id: ChannelId,
    ) -> Request<
        AuditPayload<'a, CreateChannelInvitePayload<'a>>,
        impl RequestFn<AuditPayload<'a, CreateChannelInvitePayload<'a>>, Output = Invite> + 'a,
    > {
        Request::new(
            AuditPayload::default(),
            async move |payload: AuditPayload<'a, CreateChannelInvitePayload<'a>>| {
                let route = route!(POST, "/channels/{channel_id}/invites", Channel(channel_id));

                let AuditPayload { audit, mut body } = payload;

                if let Some(file) = body.target_users_file.take() {
                    let form = MultipartForm::new().json(&body)?.file("target_users_file", file);

                    let request = MultipartRequest::new(form, |form| {
                        self.inner.create_request_with_builder::<V>(&route, |builder| {
                            audit.apply(builder.multipart(form))
                        })
                    });

                    self.execute_json(route.clone(), request).await
                } else {
                    let request =
                        self.inner.create_request_with_builder::<V>(&route, |builder| {
                            audit.apply(builder.json(&body))
                        })?;

                    self.execute_json(route, request).await
                }
            },
        )
    }
}

impl<'a, F> Request<AuditPayload<'a, CreateChannelInvitePayload<'a>>, F>
where
    F: RequestFn<AuditPayload<'a, CreateChannelInvitePayload<'a>>>,
{
    /// Sets the maximum age in seconds; `0` means it never expires.
    pub const fn max_age(mut self, max_age: u32) -> Self {
        self.payload.body.max_age = Some(max_age);
        self
    }

    /// Sets the maximum number of uses; `0` means unlimited uses.
    pub const fn max_uses(mut self, max_uses: u8) -> Self {
        self.payload.body.max_uses = Some(max_uses);
        self
    }

    /// Sets whether accepting the invite grants temporary guild membership.
    pub const fn temporary(mut self, temporary: bool) -> Self {
        self.payload.body.temporary = Some(temporary);
        self
    }

    /// Controls whether Discord creates a new code instead of reusing an
    /// equivalent invite.
    pub const fn unique(mut self, unique: bool) -> Self {
        self.payload.body.unique = Some(unique);
        self
    }

    /// Targets a user's stream in the channel, replacing any application target.
    ///
    /// This selects the stream to open. Use [`Self::target_user_ids`] to limit
    /// which users can accept the invite.
    pub const fn target_stream(mut self, user_id: UserId) -> Self {
        self.payload.body.target_type = Some(InviteTargetType::STREAM);
        self.payload.body.target_user_id = Some(user_id);
        self.payload.body.target_application_id = None;
        self
    }

    /// Targets an embedded application, replacing any stream target.
    pub const fn target_application(mut self, application_id: ApplicationId) -> Self {
        self.payload.body.target_type = Some(InviteTargetType::EMBEDDED_APPLICATION);
        self.payload.body.target_application_id = Some(application_id);
        self.payload.body.target_user_id = None;
        self
    }

    /// Limits the invite to up to 1000 users from a borrowed slice or an owned vector.
    ///
    /// Setting the list discards any CSV upload previously set on the builder.
    pub fn target_user_ids(mut self, users: impl Into<Cow<'a, [UserId]>>) -> Self {
        let payload = &mut self.payload.body;

        payload.target_user_ids = Some(users.into());
        payload.target_users_file = None;

        self
    }

    /// Limits the invite to users listed in a one-column CSV of Discord user IDs.
    ///
    /// Setting the upload discards any inline list previously set on the
    /// builder and sends the request as `multipart/form-data`.
    pub fn target_user_ids_from_file(mut self, upload: Upload) -> Self {
        let payload = &mut self.payload.body;
        payload.target_user_ids = None;
        payload.target_users_file = Some(upload);
        self
    }

    /// Sets the roles granted to target users from a borrowed slice or an owned vector.
    pub fn target_user_roles(mut self, roles: impl Into<Cow<'a, [RoleId]>>) -> Self {
        self.payload.body.role_ids = Some(roles.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::client::HttpClientOptions;

    #[test]
    fn invite_builder_keeps_borrowed_ids_and_switches_target_sources()
    -> Result<(), Box<dyn std::error::Error>> {
        let client = HttpClient::new("fixture", HttpClientOptions::DEFAULT)?;
        let users = [UserId::new(41_771_983_429_993_000), UserId::new(41_771_983_429_993_001)];
        let roles = vec![RoleId::new(41_771_983_429_993_002)];
        let roles_ptr = roles.as_ptr();
        let request = client
            .create_channel_invite(ChannelId::new(1))
            .max_age(3600)
            .max_uses(10)
            .temporary(false)
            .unique(true)
            .target_stream(users[0])
            .target_application(ApplicationId::new(172_150_183_260_323_840))
            .target_user_ids(&users)
            .target_user_roles(roles);
        let body = &request.payload.body;
        assert_eq!(body.target_user_ids.as_deref().map(<[UserId]>::as_ptr), Some(users.as_ptr()));
        assert_eq!(body.role_ids.as_deref().map(<[RoleId]>::as_ptr), Some(roles_ptr));
        assert_eq!(
            serde_json::to_value(body)?,
            json!({
                "max_age": 3600,
                "max_uses": 10,
                "temporary": false,
                "unique": true,
                "target_type": 2,
                "target_application_id": "172150183260323840",
                "target_user_ids": ["41771983429993000", "41771983429993001"],
                "role_ids": ["41771983429993002"],
            }),
        );

        let request = request
            .target_user_ids_from_file(Upload::from_bytes("users.csv", "41771983429993000\n"));
        let body = &request.payload.body;
        assert!(body.target_user_ids.is_none());
        assert!(body.target_users_file.is_some());
        let value = serde_json::to_value(body)?;
        assert!(value.get("target_user_ids").is_none());
        assert!(value.get("target_users_file").is_none());

        let request = request.target_user_ids(users.as_slice());
        assert!(request.payload.body.target_users_file.is_none());
        assert_eq!(request.payload.body.target_user_ids.as_deref(), Some(users.as_slice()));
        Ok(())
    }
}
