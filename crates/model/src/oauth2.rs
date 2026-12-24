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

//! `OAuth2` authorization information.
//!
//! The `OAuth2` token and revocation endpoints accept
//! `application/x-www-form-urlencoded` bodies rather than JSON, so they are not
//! modeled here. Only the JSON body returned by `GET /oauth2/@me` is.

use std::time::SystemTime;

use cordion_macro::IdTarget;
use serde::{Deserialize, Serialize};

use crate::application::ApplicationId;
use crate::id::Identifiable;
use crate::user::User;

/// The response of `GET /oauth2/@me`.
///
/// Requires authentication with a bearer token. See [Discord's get current
/// authorization information endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/topics/oauth2#get-current-authorization-information
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct CurrentAuthorizationInformation {
    /// The application the user authorized.
    pub application: AuthorizationApplication,

    /// The scopes the user authorized the application for.
    pub scopes: Vec<String>,

    /// When the access token expires.
    #[serde(with = "crate::timestamp")]
    pub expires: SystemTime,

    /// The user who authorized the application, when the `identify` scope was
    /// granted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

/// The partial application object of a [`CurrentAuthorizationInformation`].
///
/// Discord describes this object only as a partial application object and
/// publishes no field table for it, so the fields below are the ones the
/// endpoint's own example carries. Fields that are not modeled are ignored
/// during deserialization.
#[derive(Clone, PartialEq, Eq, IdTarget, Serialize, Deserialize, Debug)]
pub struct AuthorizationApplication {
    /// The application's ID.
    pub id: ApplicationId,

    /// The application's name.
    pub name: String,

    /// The application's icon hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,

    /// The application's description.
    #[serde(default)]
    pub description: Option<String>,

    /// Whether the application has an incoming webhook.
    #[serde(default)]
    pub hook: Option<bool>,

    /// Whether only the application owner can add it to guilds.
    #[serde(default)]
    pub bot_public: Option<bool>,

    /// Whether the application's bot joins only after the full `OAuth2` code
    /// grant flow completes.
    #[serde(default)]
    pub bot_require_code_grant: Option<bool>,

    /// The hex-encoded key used to verify interactions.
    #[serde(default)]
    pub verify_key: Option<String>,
}

impl Identifiable for AuthorizationApplication {
    #[inline]
    fn id(&self) -> crate::id::Id<Self> {
        self.id.cast()
    }
}
