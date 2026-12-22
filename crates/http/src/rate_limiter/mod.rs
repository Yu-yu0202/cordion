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

//! Process-local Discord REST request reservations.
//!
//! An [`HttpClient`](crate::client::HttpClient) and its clones share this
//! state. A request reserves capacity before sending; response headers help
//! associate routes with Discord's buckets without merging independently
//! limited resources such as different channels. HTTP 429 feedback applies a
//! cooldown at the reported scope when it can be determined.
//!
//! The client manages these reservations itself. Separate clients and
//! processes do not coordinate their rate limits through this module.
//! See [Discord's rate limits documentation][rate-limits] for the server's
//! header and retry semantics.
//!
//! [rate-limits]: https://docs.discord.com/developers/topics/rate-limits

mod bucket;
pub(crate) mod feedback;
mod global;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::time::Duration;

use tokio::sync::Notify;
use tokio::sync::futures::OwnedNotified;
use tokio::time::{Instant, timeout_at};

use self::bucket::{Bucket, Check, Family, Key, Mapping};
use self::feedback::{Feedback, Scope};
use self::global::Window;
use crate::client::error::HttpError;
use crate::route::{AuthScope, RouteKey, RoutePattern};

const GC_INTERVAL: Duration = Duration::from_secs(60);
const TTL: Duration = Duration::from_secs(300);
const FALLBACK: Duration = Duration::from_secs(1);

pub(crate) struct RateLimiter {
    state: Mutex<State>,
    changed: Notify,
}

struct State {
    routes: HashMap<RoutePattern, Mapping>,
    buckets: HashMap<Key, Bucket>,
    bot: Window,
    anonymous: Option<Window>,
    flight: usize,
    recovering: bool,
    gc: Instant,
}

struct Reservation<'r> {
    route: &'r RouteKey,
    source: Key,
    revision: u64,
    pending: Option<Pending>,
}

struct Pending {
    scope: Scope,
    observed: Key,
    quota: Option<(u32, Instant)>,
    has_hash: bool,
}

#[must_use]
pub(crate) struct Permit<'a> {
    limiter: &'a RateLimiter,
    reservation: Option<Reservation<'a>>,
}

struct Wait {
    until: Option<Instant>,
    bucket: Option<OwnedNotified>,
}
enum Decision<'a> {
    Granted(Reservation<'a>),
    Wait(Wait),
}

impl RateLimiter {
    pub(crate) fn new() -> Self {
        Self {
            changed: Notify::new(),
            state: Mutex::new(State {
                routes: HashMap::new(),
                buckets: HashMap::new(),
                flight: 0,
                recovering: false,
                bot: Window::new(),
                anonymous: None,
                gc: Instant::now() + GC_INTERVAL,
            }),
        }
    }

    pub(crate) async fn acquire<'a>(
        &'a self,
        route: &'a RouteKey,
        deadline: Instant,
    ) -> Result<Permit<'a>, HttpError> {
        loop {
            let mut shared = pin!(self.changed.notified());
            let decision = {
                let mut state = self.state.lock().map_err(|_| HttpError::Limiter)?;
                let now = Instant::now();
                if now >= deadline {
                    return Err(HttpError::Deadline);
                }
                state.reserve(route, now)
            };
            match decision {
                Decision::Granted(r) => return Ok(Permit { limiter: self, reservation: Some(r) }),
                Decision::Wait(wait) => {
                    let mut bucket = pin!(wait.bucket);
                    let wake = poll_fn(|cx| {
                        if shared.as_mut().poll(cx).is_ready()
                            || bucket.as_mut().as_pin_mut().is_some_and(|n| n.poll(cx).is_ready())
                        {
                            Poll::Ready(())
                        } else {
                            Poll::Pending
                        }
                    });
                    let _ = timeout_at(wait.until.unwrap_or(deadline).min(deadline), wake).await;
                },
            }
        }
    }
}

impl State {
    fn window(&mut self, auth: AuthScope) -> &mut Window {
        match auth {
            AuthScope::Bot => &mut self.bot,
            AuthScope::Anonymous => self.anonymous.get_or_insert_with(Window::new),
        }
    }

    fn collect(&mut self, now: Instant) {
        self.gc = now + GC_INTERVAL;
        if self.recovering {
            return;
        }
        self.buckets.retain(|_, b| {
            b.flight != 0
                || now - b.used < TTL
                || b.deadline().is_some_and(|t| t > now)
                || b.notify.as_ref().is_some_and(|n| Arc::strong_count(n) > 1)
        });
        for (pattern, mapping) in &mut self.routes {
            let before = mapping.overrides.len();
            mapping.overrides.retain(|(major, hash)| {
                // Forgetting an exception must lead to a cold probe, never
                // straight into a live default bucket's parallel quota.
                Some(hash).into_iter().chain(mapping.default.as_ref()).any(|candidate| {
                    self.buckets.contains_key(&Key {
                        auth: pattern.auth,
                        major: major.clone(),
                        family: Family::Known(candidate.clone()),
                    })
                })
            });
            if before != mapping.overrides.len() {
                mapping.revision += 1;
                mapping.overrides.shrink_to_fit();
            }
        }
        if self.buckets.capacity() > 1024.max(self.buckets.len().saturating_mul(4)) {
            self.buckets.shrink_to_fit();
        }
    }

    fn reserve<'a>(&mut self, route: &'a RouteKey, now: Instant) -> Decision<'a> {
        if now >= self.gc {
            self.collect(now);
        }
        if self.recovering || self.window(route.pattern.auth).parsing != 0 {
            return Decision::Wait(Wait { until: None, bucket: None });
        }
        let global = self.window(route.pattern.auth).until(now);
        let mapping = self.routes.entry(route.pattern.clone()).or_default();
        let source = mapping.key(route);
        let revision = mapping.revision;
        let bucket = self.buckets.entry(source.clone()).or_insert_with(|| Bucket::new(now));
        let check = bucket.check(now);
        if matches!(check, Check::Ready) && global.is_none() {
            bucket.reserve(now);
            self.window(route.pattern.auth).requests.push_back(now);
            self.flight += 1;
            return Decision::Granted(Reservation { route, source, revision, pending: None });
        }
        let until = global.max(if let Check::Until(t) = check {
            Some(t)
        } else {
            None
        });
        let notify = (!matches!(check, Check::Ready)).then(|| {
            bucket
                .notify
                .get_or_insert_with(|| Arc::new(Notify::new()))
                .clone()
                .notified_owned()
        });
        Decision::Wait(Wait { until, bucket: notify })
    }

    fn bucket(&mut self, key: &Key, now: Instant) -> &mut Bucket {
        self.buckets.entry(key.clone()).or_insert_with(|| Bucket::new(now))
    }

    fn cooldown(
        &mut self,
        r: &Reservation<'_>,
        observed: Option<&Key>,
        scope: Scope,
        until: Instant,
        now: Instant,
    ) {
        if matches!(scope, Scope::Global | Scope::Unknown) {
            let window = self.window(r.source.auth);
            window.blocked = window.blocked.max(Some(until));
        }
        if scope == Scope::Global {
            return;
        }
        let current = self.routes[&r.route.pattern].key(r.route);
        let mut block = |key: &Key| {
            let b = self.bucket(key, now);
            b.blocked = b.blocked.max(Some(until));
            if scope == Scope::Shared && matches!(key.family, Family::Known(_)) {
                let auth = match key.auth {
                    AuthScope::Bot => AuthScope::Anonymous,
                    AuthScope::Anonymous => AuthScope::Bot,
                };
                let other = self.bucket(&Key { auth, ..key.clone() }, now);
                other.blocked = other.blocked.max(Some(until));
            }
        };
        if let Some(key) = observed {
            block(key);
        } else {
            block(&r.source);
            if current != r.source {
                block(&current);
            }
        }
    }

    /// Called only when source, observed and resolved keys disagree. A first
    /// default also redirects *other majors'* provisional buckets.
    fn reconcile(
        &mut self,
        r: &Reservation<'_>,
        observed: &Key,
        feedback: Feedback<'_>,
        now: Instant,
    ) {
        #[expect(clippy::expect_used, reason = "static route entries survive GC")]
        let mapping = self.routes.get_mut(&r.route.pattern).expect("reserved route");
        let current = mapping.key(r.route);
        let first = mapping.default.is_none() && feedback.hash.is_some();
        let provisional: Vec<_> = if first {
            self.buckets
                .iter()
                .filter(|(k, _)| k.family == r.source.family && *k != &r.source)
                .map(|(k, b)| (k.clone(), b.deadline()))
                .collect()
        } else {
            Vec::new()
        };
        if current != *observed
            && feedback.hash.is_some()
            && mapping.revision == r.revision
            && let Family::Known(hash) = &observed.family
        {
            mapping.learn(&r.route.major, hash.clone());
        }
        let old = &self.buckets[&r.source];
        // Only an isolated, unlearned probe may seed a new window.
        if first
            && provisional.is_empty()
            && old.flight == 0
            && !self.recovering
            && old.deadline().is_none_or(|t| t <= now)
            && self.buckets.get(observed).is_none_or(|b| b.flight == 0)
        {
            if let Some(target) = self.buckets.get_mut(observed) {
                target.debit_probe();
            }
            return;
        }
        self.recovering = true;
        let until = [&r.source, observed, &current]
            .into_iter()
            .filter_map(|k| self.buckets.get(k)?.deadline())
            .chain(feedback.quota.map(|(_, t)| t))
            .chain(feedback.retry)
            .filter(|t| *t > now)
            .max()
            .unwrap_or(now + FALLBACK);
        for key in [&r.source, observed, &current] {
            self.bucket(key, now).recover(until);
        }
        for (old, deadline) in provisional {
            let next = Key {
                family: observed.family.clone(),
                ..old.clone()
            };
            let t = deadline
                .max(self.buckets.get(&next).and_then(Bucket::deadline))
                .unwrap_or(until)
                .max(until);
            self.bucket(&old, now).recover(t);
            self.bucket(&next, now).recover(t);
        }
    }

    fn finish(&mut self, r: Reservation<'_>, info: Option<Feedback<'_>>, changed: &Notify) {
        let now = Instant::now();
        #[expect(
            clippy::expect_used,
            reason = "an outstanding reservation pins its source bucket"
        )]
        let source = self.buckets.get_mut(&r.source).expect("GC retains outstanding reservations");
        source.flight -= 1;
        source.used = now;
        if source.flight == 0 {
            source.wake();
        }
        self.flight -= 1;
        // Cancellation during body I/O still delivers the quota and hash
        // already received in headers. The pending reservation pins its source.
        let info = info.or_else(|| {
            let p = r.pending.as_ref()?;
            Some(Feedback {
                hash: match &p.observed.family {
                    Family::Known(hash) if p.has_hash => Some(hash.as_ref()),
                    _ => None,
                },
                scope: p.scope,
                quota: p.quota,
                retry: None,
            })
        });
        if let Some(f) = info {
            let observed = r.source.observed(f.hash);
            let current = self.routes[&r.route.pattern].key(r.route);
            if observed != r.source || current != observed {
                self.reconcile(&r, &observed, f, now);
                changed.notify_waiters();
            }
            if let Some((n, t)) = f.quota {
                self.bucket(&observed, now).update(n, t, now);
            }
        }
        if let Some(p) = &r.pending {
            self.cooldown(
                &r,
                p.has_hash.then_some(&p.observed),
                info.map_or(p.scope, |f| f.scope),
                info.and_then(|f| f.retry).unwrap_or(now + FALLBACK),
                now,
            );
            self.window(r.source.auth).parsing -= 1;
            changed.notify_waiters();
        } else if let Some(f) = info
            && let Some(t) = f.retry
        {
            let observed = f.hash.map(|hash| r.source.observed(Some(hash)));
            self.cooldown(&r, observed.as_ref(), f.scope, t, now);
            changed.notify_waiters();
        }
        if self.recovering && self.flight == 0 {
            self.recovering = false;
            changed.notify_waiters();
        }
    }
}

impl Permit<'_> {
    pub(crate) fn begin_429(&mut self, f: Feedback<'_>) -> Result<(), HttpError> {
        let r = self
            .reservation
            .as_mut()
            .filter(|r| r.pending.is_none())
            .ok_or(HttpError::Limiter)?;
        let mut state = self.limiter.state.lock().map_err(|_| HttpError::Limiter)?;
        let observed = r.source.observed(f.hash);
        if let Some(t) = f.retry {
            state.cooldown(r, f.hash.map(|_| &observed), f.scope, t, Instant::now());
        }
        state.window(r.source.auth).parsing += 1;
        r.pending = Some(Pending {
            scope: f.scope,
            observed,
            quota: f.quota,
            has_hash: f.hash.is_some(),
        });
        self.limiter.changed.notify_waiters();
        Ok(())
    }

    pub(crate) fn complete(mut self, feedback: Feedback<'_>) -> Result<(), HttpError> {
        let mut state = self.limiter.state.lock().map_err(|_| HttpError::Limiter)?;
        if let Some(r) = self.reservation.take() {
            state.finish(r, Some(feedback), &self.limiter.changed);
        }
        Ok(())
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        if let Some(r) = self.reservation.take()
            && let Ok(mut state) = self.limiter.state.lock()
        {
            state.finish(r, None, &self.limiter.changed);
        }
    }
}
