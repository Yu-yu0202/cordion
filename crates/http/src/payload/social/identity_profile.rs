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

//! Payloads for identity profile endpoints.

use std::borrow::Cow;

use cordion_model::social::identity_profile::ProfileData;
use serde::Serialize;

/// The body of the profile update endpoint.
///
/// Both fields are optional. Including [`data`](Self::data) replaces the stored
/// profile data entirely, so the request must always send the complete set of
/// fields to keep.
///
/// See [Discord's update application identity profile endpoint][endpoint] for
/// details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/application-identity-profile#update-application-identity-profile
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct UpdateApplicationIdentityProfilePayload<'a> {
    /// The user's username in the external system.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<Cow<'a, str>>,

    /// The profile data to write.
    ///
    /// Omitting this field leaves the existing profile data untouched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Cow<'a, ProfileData>>,
}

/// The body of `POST /users/{user_id}/application-identities/{application_id}/{provider_type}/{provider_issued_user_id}/delete`.
///
/// The whole body is optional; sending `{}` matches the identity by the path
/// parameters alone.
///
/// See [Discord's delete application identity endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/application-identity-profile#delete-application-identity
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct DeleteApplicationIdentityPayload<'a> {
    /// The provider-specific identifier that disambiguates the identity to
    /// delete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<Cow<'a, str>>,
}
