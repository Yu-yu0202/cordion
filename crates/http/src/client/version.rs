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

//! Version markers for [`HttpClient`](super::HttpClient).
//!
//! The version selects the API URL used by the client.
//! [`Latest`] means the newest version supported by this crate.

use crate::client::version::__seal_api_version::Sealed;

/// An API version definition for the Discord API.
///
/// This trait is sealed and cannot be implemented outside of this crate.
#[sealed::sealed]
pub trait ApiVersion: Send + Sync + 'static {
    /// The version number of the API.
    const VERSION: u8;
    /// The base URL for the API version.
    const BASE_URL: &'static str;
    /// The version number of the Discord Gateway.
    const GATEWAY_VERSION: u8;

    /// Returns the full URL for a given path in this API version.
    ///
    /// `path` should start with `/`, for example `/users/@me`. This appends the
    /// path verbatim; it does not expand placeholders or percent-encode values.
    #[must_use]
    #[inline(always)]
    fn url(path: &str) -> String {
        let mut s = String::with_capacity(Self::BASE_URL.len() + path.len());
        s.push_str(Self::BASE_URL);
        s.push_str(path);
        s
    }
}

/// The latest API version supported by this crate.
pub type Latest = V10;

/// Discord API version 10.
#[derive(Clone, Copy, Debug)]
pub struct V10;

impl Sealed for V10 {}
impl ApiVersion for V10 {
    const VERSION: u8 = 10;
    const BASE_URL: &'static str = "https://discord.com/api/v10";
    const GATEWAY_VERSION: u8 = 10;
}

/// Discord API version 9.
#[derive(Clone, Copy, Debug)]
pub struct V9;

impl Sealed for V9 {}
impl ApiVersion for V9 {
    const VERSION: u8 = 9;
    const BASE_URL: &'static str = "https://discord.com/api/v9";
    const GATEWAY_VERSION: u8 = 9;
}
