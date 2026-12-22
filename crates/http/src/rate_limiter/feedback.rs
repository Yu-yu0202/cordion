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

use std::time::Duration;

use reqwest::header::HeaderMap;
use tokio::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    User,
    Shared,
    Global,
    Unknown,
}

#[derive(Clone, Copy)]
pub(crate) struct Feedback<'a> {
    pub hash: Option<&'a str>,
    pub quota: Option<(u32, Instant)>,
    pub scope: Scope,
    pub retry: Option<Instant>,
}

fn deadline(now: Instant, seconds: f64) -> Option<Instant> {
    now.checked_add(Duration::try_from_secs_f64(seconds).ok()?)?
        .checked_add(Duration::from_millis(50))
}

impl<'a> Feedback<'a> {
    pub(crate) fn headers(headers: &'a HeaderMap, now: Instant) -> Self {
        let get =
            |name| headers.get(name).and_then(|v: &reqwest::header::HeaderValue| v.to_str().ok());
        let after = |name| deadline(now, get(name)?.parse().ok()?);
        let quota = (|| {
            let remaining = get("x-ratelimit-remaining")?.parse::<u32>().ok()?;
            if headers.contains_key("x-ratelimit-limit")
                && remaining > get("x-ratelimit-limit")?.parse::<u32>().ok()?
            {
                return None;
            }
            Some((remaining, after("x-ratelimit-reset-after")?))
        })();
        let scope = match (get("x-ratelimit-global"), get("x-ratelimit-scope")) {
            (Some("true"), _) | (_, Some("global")) => Scope::Global,
            (_, Some("user")) => Scope::User,
            (_, Some("shared")) => Scope::Shared,
            _ => Scope::Unknown,
        };
        Self {
            hash: get("x-ratelimit-bucket").filter(|s| !s.is_empty()),
            quota,
            scope,
            retry: after("retry-after"),
        }
    }

    pub(crate) fn body(&mut self, bytes: &[u8], received: Instant) {
        // Read fields independently: one malformed field must not hide the other.
        if let Ok(json) = serde_json::from_slice::<serde_json::Value>(bytes) {
            self.retry =
                self.retry.max(json["retry_after"].as_f64().and_then(|s| deadline(received, s)));
            match json["global"].as_bool() {
                Some(true) => self.scope = Scope::Global,
                Some(false) if self.scope == Scope::Unknown => self.scope = Scope::User,
                _ => {},
            }
        }
    }
}
