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

use reqwest::header::HeaderValue;
use reqwest::redirect;

use crate::client::error::{HttpClientInitError, HttpError};
use crate::client::version::ApiVersion;
use crate::client::{HttpClientOptions, USER_AGENT};
use crate::rate_limiter::RateLimiter;
use crate::route::Route;

pub(crate) struct HttpClientInner {
    pub(crate) client: reqwest::Client,
    pub(crate) limiter: RateLimiter,
    pub(super) authorization: HeaderValue,
}

impl HttpClientInner {
    pub(crate) fn new(
        token: String,
        options: HttpClientOptions,
    ) -> Result<Self, HttpClientInitError> {
        let HttpClientOptions {
            timeout,
            connection_timeout,
            pool_idle_timeout,
            pool_max_idle,
        } = options;

        let client = reqwest::Client::builder()
            .timeout(timeout)
            .connect_timeout(connection_timeout)
            .pool_idle_timeout(pool_idle_timeout)
            .pool_max_idle_per_host(pool_max_idle)
            .user_agent(USER_AGENT)
            .redirect(redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .map_err(HttpClientInitError::new)?;

        let mut authorization = HeaderValue::from_str(&format!("Bot {token}"))
            .map_err(|_| HttpClientInitError::InvalidToken)?;

        authorization.set_sensitive(true);

        Ok(Self {
            client,
            authorization,
            limiter: RateLimiter::new(),
        })
    }

    pub(crate) fn create_request<V: ApiVersion>(
        &self,
        route: &Route,
    ) -> Result<reqwest::Request, HttpError> {
        self.create_request_with_builder::<V>(route, |builder| builder)
    }

    pub(crate) fn create_request_with_builder<V: ApiVersion>(
        &self,
        route: &Route,
        builder_fn: impl FnOnce(reqwest::RequestBuilder) -> reqwest::RequestBuilder,
    ) -> Result<reqwest::Request, HttpError> {
        let builder = self.client.request(route.key.pattern.method.clone(), V::url(&route.path));
        let builder = builder_fn(builder);
        builder.build().map_err(HttpError::transport)
    }
}

impl std::fmt::Debug for HttpClientInner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpClientInner").finish_non_exhaustive()
    }
}
