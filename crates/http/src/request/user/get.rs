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

//! Requests for getting user informations.

use cordion_model::user::{User, UserId};

use crate::client::HttpClient;
use crate::client::version::ApiVersion;
use crate::request::{Request, RequestFn};
use crate::route::route;

impl<V: ApiVersion> HttpClient<V> {
    /// Gets the authenticated user.
    ///
    /// # Errors
    /// The awaited request yields [`HttpError`](crate::client::error::HttpError)
    /// if it fails.
    pub fn get_current_user(&self) -> Request<(), impl RequestFn<(), Output = User>> {
        Request::new((), async move |()| {
            let route = route!(GET, "/users/@me");
            let request = self.inner.create_request::<V>(&route)?;

            self.execute_json(route, request).await
        })
    }

    /// Gets a user by their ID.
    ///
    /// # Errors
    /// The awaited request yields [`HttpError`](crate::client::error::HttpError)
    /// if it fails.
    pub fn get_user(&self, user_id: UserId) -> Request<(), impl RequestFn<(), Output = User>> {
        Request::new((), async move |()| {
            let route = route!(GET, "/users/{user_id}", None);
            let request = self.inner.create_request::<V>(&route)?;

            self.execute_json(route, request).await
        })
    }
}
