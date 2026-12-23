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

//! Request for editing a channel's permission.

use cordion_model::channel::ChannelId;
use cordion_model::permission::Permission;

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::payload::channel::EditChannelPermissionsPayload;
use crate::request::channel::permission::PermissionTarget;
use crate::request::{AuditPayload, Request, RequestFn};

impl<V: ApiVersion> HttpClient<V> {
    /// Sets the permission overwrite for a role or member in a guild channel.
    ///
    /// The builder starts with empty `allow` and `deny` sets. It sends both
    /// complete sets, so include every explicit permission bit the overwrite
    /// should retain.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_http::request::channel::permission::PermissionTarget;
    /// use cordion_model::{channel::ChannelId, permission::Permission, role::RoleId};
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, role_id: RoleId) -> Result<(), HttpError> {
    /// client
    ///     .edit_channel_permissions(channel_id, PermissionTarget::Role(role_id))
    ///     .allow(Permission::VIEW_CHANNEL)
    ///     .deny(Permission::SEND_MESSAGES)
    ///     .reason("Make the channel read-only for this role")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn edit_channel_permissions(
        &self,
        channel_id: ChannelId,
        target: PermissionTarget,
    ) -> Request<
        AuditPayload<'_, EditChannelPermissionsPayload>,
        impl RequestFn<AuditPayload<'_, EditChannelPermissionsPayload>, Output = ()>,
    > {
        let (id, kind) = target.into_parts();
        Request::new(
            AuditPayload::new(
                Default::default(),
                EditChannelPermissionsPayload {
                    allow: Some(Permission::NONE),
                    deny: Some(Permission::NONE),
                    kind,
                },
            ),
            async move |payload: AuditPayload<'_, EditChannelPermissionsPayload>| {
                let route = crate::route::route!(
                    PUT,
                    "/channels/{channel_id}/permissions/{id}",
                    Channel(channel_id)
                );
                let request = self.inner.create_request_with_builder::<V>(&route, |builder| {
                    payload.audit.apply(builder).json(&payload.body)
                })?;

                self.execute_empty(route, request).await
            },
        )
    }
}

impl<'a, F> Request<AuditPayload<'a, EditChannelPermissionsPayload>, F>
where
    F: RequestFn<AuditPayload<'a, EditChannelPermissionsPayload>>,
{
    /// Adds the specified bits to `allow` and removes them from `deny`.
    pub fn allow(mut self, permissions: Permission) -> Self {
        let body = &mut self.payload.body;
        body.allow.get_or_insert(Permission::NONE).insert(permissions);
        body.deny.get_or_insert(Permission::NONE).remove(permissions);
        self
    }

    /// Adds the specified bits to `deny` and removes them from `allow`.
    pub fn deny(mut self, permissions: Permission) -> Self {
        let body = &mut self.payload.body;
        body.deny.get_or_insert(Permission::NONE).insert(permissions);
        body.allow.get_or_insert(Permission::NONE).remove(permissions);
        self
    }

    /// Removes the specified bits from both `allow` and `deny`.
    ///
    /// This makes no explicit decision for those bits in this overwrite.
    /// Other roles or overwrites may still affect the member's permissions.
    pub fn neutral(mut self, permissions: Permission) -> Self {
        let body = &mut self.payload.body;
        body.allow.get_or_insert(Permission::NONE).remove(permissions);
        body.deny.get_or_insert(Permission::NONE).remove(permissions);
        self
    }
}
