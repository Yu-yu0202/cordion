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

use std::collections::VecDeque;
use std::time::Duration;

use tokio::time::Instant;

pub(super) struct Window {
    pub requests: VecDeque<Instant>,
    pub blocked: Option<Instant>,
    pub parsing: usize,
}

// Also used as a conservative IP-local budget for anonymous requests.
const REQUESTS_PER_SECOND: usize = 50;

impl Window {
    pub(super) fn new() -> Self {
        Self {
            requests: VecDeque::with_capacity(REQUESTS_PER_SECOND),
            blocked: None,
            parsing: 0,
        }
    }

    pub(super) fn until(&mut self, now: Instant) -> Option<Instant> {
        let window = Duration::from_secs(1);
        while self.requests.front().is_some_and(|t| now - *t >= window) {
            let _ = self.requests.pop_front();
        }
        let full = (self.requests.len() >= REQUESTS_PER_SECOND).then(|| self.requests[0] + window);
        full.max(self.blocked.filter(|t| *t > now))
    }
}
