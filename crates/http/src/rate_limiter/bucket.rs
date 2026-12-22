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

//! Per-resource quotas and mappings from route patterns to observed buckets.
//!
//! Once Discord supplies a bucket hash, routes with the same hash can share
//! observations for the same major resource and authentication scope. Until
//! then, a bucket allows at most one probe at a time when its quota is unknown.

use std::sync::Arc;

use tokio::sync::Notify;
use tokio::time::Instant;

use crate::route::{AuthScope, MajorParameter, RouteKey, RoutePattern};

#[derive(Default)]
pub(super) struct Mapping {
    pub default: Option<Arc<str>>,
    pub overrides: Vec<(MajorParameter, Arc<str>)>,
    pub revision: u64,
}

impl Mapping {
    pub(super) fn key(&self, route: &RouteKey) -> Key {
        let hash = self
            .overrides
            .iter()
            .find(|(major, _)| major == &route.major)
            .map(|(_, hash)| hash)
            .or(self.default.as_ref());
        Key {
            auth: route.pattern.auth,
            major: route.major.clone(),
            family: hash.map_or_else(
                || Family::Unknown(route.pattern.clone()),
                |h| Family::Known(h.clone()),
            ),
        }
    }

    pub(super) fn learn(&mut self, major: &MajorParameter, hash: Arc<str>) {
        self.revision += 1;
        if let Some(default) = &self.default {
            self.overrides.retain(|(key, _)| key != major);
            if hash != *default {
                self.overrides.push((major.clone(), hash));
            }
        } else {
            self.default = Some(hash);
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum Family {
    Unknown(RoutePattern),
    Known(Arc<str>),
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Key {
    pub family: Family,
    pub auth: AuthScope,
    pub major: MajorParameter,
}

impl Key {
    pub(super) fn observed(&self, hash: Option<&str>) -> Self {
        match (&self.family, hash) {
            (_, None) => self.clone(),
            (Family::Known(old), Some(new)) if old.as_ref() == new => self.clone(),
            (_, Some(new)) => Self {
                family: Family::Known(new.into()),
                ..self.clone()
            },
        }
    }
}

#[derive(Clone, Copy)]
enum Quota {
    Unknown,
    Known(u32, Instant),
    Recovering(Instant),
}

pub(super) enum Check {
    Ready,
    Until(Instant),
    Change,
}

pub(super) struct Bucket {
    quota: Quota,
    pub flight: u32,
    pub blocked: Option<Instant>,
    pub used: Instant,
    pub notify: Option<Arc<Notify>>,
}

impl Bucket {
    pub(super) const fn new(now: Instant) -> Self {
        Self {
            quota: Quota::Unknown,
            flight: 0,
            blocked: None,
            used: now,
            notify: None,
        }
    }

    pub(super) fn check(&mut self, now: Instant) -> Check {
        if let Some(t) = self.blocked.filter(|t| *t > now) {
            return Check::Until(t);
        }
        match self.quota {
            Quota::Known(0, t) | Quota::Recovering(t) if t > now => Check::Until(t),
            Quota::Known(_, t) if t > now => Check::Ready,
            _ if self.flight != 0 => Check::Change,
            _ => {
                self.quota = Quota::Unknown;
                Check::Ready
            },
        }
    }

    pub(super) const fn reserve(&mut self, now: Instant) {
        if let Quota::Known(ref mut n, _) = self.quota {
            *n -= 1;
        }
        self.flight += 1;
        self.used = now;
    }

    /// A provisional request hit this bucket without reserving here.
    pub(super) const fn debit_probe(&mut self) {
        if let Quota::Known(ref mut n, _) = self.quota {
            *n = n.saturating_sub(1);
        }
    }

    pub(super) fn deadline(&self) -> Option<Instant> {
        self.blocked.max(match self.quota {
            Quota::Unknown => None,
            Quota::Recovering(t) | Quota::Known(_, t) => Some(t),
        })
    }

    pub(super) fn recover(&mut self, until: Instant) {
        self.quota = Quota::Recovering(self.deadline().unwrap_or(until).max(until));
    }

    pub(super) fn update(&mut self, remaining: u32, until: Instant, now: Instant) {
        let bound = remaining.saturating_sub(self.flight);
        self.quota = match self.quota {
            Quota::Unknown => Quota::Known(bound, until),
            // A delayed old-window response cannot grant the first parallel
            // reservations in a new window. Preserve its reported deadline.
            Quota::Known(_, t) if t <= now => Quota::Recovering(until),
            Quota::Known(old, t) => Quota::Known(old.min(bound), t.max(until)),
            Quota::Recovering(t) => Quota::Recovering(t.max(until)),
        };
    }

    pub(super) fn wake(&self) {
        if let Some(n) = &self.notify {
            n.notify_waiters();
        }
    }
}
