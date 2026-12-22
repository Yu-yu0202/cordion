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

#![allow(clippy::unwrap_used)]

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::message::MessageId;
use cordion_model::webhook::WebhookId;
use reqwest::header::HeaderMap;
use tokio::time::advance;

use super::*;
use crate::route::{MajorParameter, RoutePartition, route};

fn channel(n: u64) -> RouteKey {
    let channel_id = ChannelId::new(n);
    route!(GET, "/channels/{channel_id}", Channel(channel_id),).key
}

fn quota(hash: &'static str, n: u32, t: Instant) -> Feedback<'static> {
    Feedback {
        quota: Some((n, t)),
        hash: Some(hash),
        scope: Scope::Unknown,
        retry: None,
    }
}

async fn permit<'a>(rl: &'a RateLimiter, route: &'a RouteKey) -> Permit<'a> {
    rl.acquire(route, Instant::now() + Duration::from_secs(2)).await.unwrap()
}

fn waiting(rl: &RateLimiter, key: &RouteKey) -> Wait {
    let mut state = rl.state.lock().unwrap();
    let count = state.bot.requests.len();
    let Decision::Wait(wait) = state.reserve(key, Instant::now()) else {
        panic!("unexpected permit")
    };
    assert!(state.bot.requests.len() <= count);
    wait
}

fn flight(rl: &RateLimiter, n: usize) {
    let state = rl.state.lock().unwrap();
    assert_eq!(state.flight, n);
    assert_eq!(state.buckets.values().map(|b| b.flight as usize).sum::<usize>(), n);
}

#[test]
fn route_identity_and_partition() {
    assert!(matches!(route!(GET, "/gateway/bot",).path, Cow::Borrowed(_)));
    let id = 10;
    let user = route!(GET, "/users/{id}", None,);
    let id = 11;
    assert_eq!(user.path, "/users/10");
    assert_eq!(user.key, route!(GET, "/users/{id}", None).key);
    assert_ne!(user.key, route!(POST, "/users/{id}", None).key);
    assert_ne!(user.key, route!(anonymous, GET, "/users/{id}", None).key);
    assert_ne!(
        user.key,
        route!(GET, "/users/{id}", None)
            .with_partition(RoutePartition::DeleteOldMessage)
            .key
    );
    assert_ne!(channel(1), channel(2));
    let secret = "sensitive";
    let major = MajorParameter::WebhookWithToken(WebhookId::new(9), Arc::from(secret));
    assert_eq!(format!("{major:?}"), "WebhookWithToken(9, [redacted])");
    let id = MessageId::new(1 << 22);
    let threshold = id.timestamp() + 14 * 86400000;
    for now in [0, threshold - 1] {
        assert_eq!(
            RoutePartition::delete_message(id, std::time::UNIX_EPOCH + Duration::from_millis(now),),
            RoutePartition::Default,
        );
    }
    for now in [threshold, threshold + 1] {
        assert_eq!(
            RoutePartition::delete_message(id, std::time::UNIX_EPOCH + Duration::from_millis(now),),
            RoutePartition::DeleteOldMessage,
        );
    }
}

#[test]
fn untrusted_headers_and_json() {
    let now = Instant::now();
    for bad in ["-1", "nan", "inf", "1e120", "garbage", ""] {
        let mut h = HeaderMap::new();
        let _ = h.insert("retry-after", bad.parse().unwrap());
        let _ = h.insert("x-ratelimit-reset-after", bad.parse().unwrap());
        let _ = h.insert("x-ratelimit-remaining", "1".parse().unwrap());
        let f = Feedback::headers(&h, now);
        assert!(f.retry.is_none() && f.quota.is_none());
    }
    let mut h = HeaderMap::new();
    for (key, value) in [
        ("retry-after", "1"),
        ("x-ratelimit-limit", "1"),
        ("x-ratelimit-remaining", "2"),
        ("x-ratelimit-reset-after", "0.5"),
    ] {
        let _ = h.insert(key, value.parse().unwrap());
    }
    let mut f = Feedback::headers(&h, now);
    assert!(f.quota.is_none());
    f.body(br#"{"retry_after":1.75,"global":true}"#, now);
    assert!(f.scope == Scope::Global);
    assert_eq!(f.retry, Some(now + Duration::from_millis(1800)));
    f.body(br#"{"retry_after":0.2,"global":false}"#, now);
    assert!(f.scope == Scope::Global);
    assert_eq!(f.retry, Some(now + Duration::from_millis(1800)));
}

#[tokio::test(start_paused = true)]
async fn parallel_reverse_feedback_and_window_drain() {
    let rl = RateLimiter::new();
    let key = channel(1);
    let reset = Instant::now() + FALLBACK;
    let probe = permit(&rl, &key).await;
    let waiter = waiting(&rl, &key).bucket.unwrap();
    probe.complete(quota("one", 4, reset)).unwrap();
    // Notification between the state check and the first poll is retained.
    timeout_at(reset, waiter).await.unwrap();
    let mut permits = Vec::new();
    for _ in 0..4 {
        permits.push(permit(&rl, &key).await);
    }
    flight(&rl, 4);
    for n in 0..3 {
        assert_eq!(waiting(&rl, &key).until, Some(reset));
        permits.pop().unwrap().complete(quota("one", n, reset)).unwrap();
    }
    advance(FALLBACK).await;
    let waiter = waiting(&rl, &key).bucket.unwrap();
    drop(permits);
    waiter.await;
    let new = permit(&rl, &key).await;
    assert!(waiting(&rl, &key).until.is_none());
    drop(new);
    flight(&rl, 0);
}

#[tokio::test(start_paused = true)]
async fn stale_feedback_and_provisional_majors() {
    let rl = RateLimiter::new();
    let a = channel(1);
    let b = channel(2);
    let t = Instant::now() + FALLBACK;
    let p = permit(&rl, &a).await;
    let stale = permit(&rl, &b).await;
    p.complete(quota("default", 4, t)).unwrap();
    assert!(rl.state.lock().unwrap().recovering);
    let _ = waiting(&rl, &channel(3));
    stale.complete(quota("override", 5, t)).unwrap();
    flight(&rl, 0);
    assert_eq!(waiting(&rl, &b).until, Some(t));
    advance(FALLBACK).await;
    let p = permit(&rl, &b).await;
    assert!(
        matches!(&p.reservation.as_ref().unwrap().source.family, Family::Known(h) if h.as_ref()=="default")
    );
    p.complete(quota("override", 5, t + FALLBACK)).unwrap();
    advance(FALLBACK).await;
    let p = permit(&rl, &b).await;
    assert!(
        matches!(&p.reservation.as_ref().unwrap().source.family, Family::Known(h) if h.as_ref()=="override")
    );
    let other = permit(&rl, &a).await;
    assert!(
        matches!(&other.reservation.as_ref().unwrap().source.family, Family::Known(h) if h.as_ref()=="default")
    );
}

#[tokio::test(start_paused = true)]
async fn global_is_atomic_and_scope_local() {
    let rl = RateLimiter::new();
    let bot = channel(1);
    let anon = route!(anonymous, POST, "/interactions/callback").key;
    let t = Instant::now();
    for _ in 0..50 {
        drop(permit(&rl, &bot).await);
    }
    assert_eq!(waiting(&rl, &bot).until, Some(t + FALLBACK));
    flight(&rl, 0);
    drop(permit(&rl, &anon).await);
    drop(permit(&rl, &bot).await);
    assert_eq!(Instant::now(), t + FALLBACK);
}

#[tokio::test(start_paused = true)]
async fn concurrent_429_gates_release_with_atomic_fallback() {
    let rl = RateLimiter::new();
    let a = channel(1);
    let b = channel(2);
    let mut p = permit(&rl, &a).await;
    let mut q = permit(&rl, &b).await;
    let headers = HeaderMap::new();
    let f = Feedback::headers(&headers, Instant::now());
    p.begin_429(f).unwrap();
    q.begin_429(f).unwrap();
    drop(p);
    assert!(waiting(&rl, &a).until.is_none());
    drop(q);
    assert_eq!(waiting(&rl, &channel(3)).until, Some(Instant::now() + FALLBACK));
    flight(&rl, 0);
}

#[tokio::test(start_paused = true)]
async fn shared_cooldown_outlives_quota_and_gc() {
    let rl = RateLimiter::new();
    let bot = channel(1);
    let mut anon = bot.clone();
    anon.pattern.auth = AuthScope::Anonymous;
    let now = Instant::now();
    for k in [&bot, &anon] {
        permit(&rl, k).await.complete(quota("resource", 4, now + FALLBACK)).unwrap();
    }
    let until = now + TTL + TTL;
    let mut f = quota("resource", 3, now + FALLBACK);
    f.scope = Scope::Shared;
    f.retry = Some(until);
    permit(&rl, &bot).await.complete(f).unwrap();
    advance(TTL).await;
    let waiter = waiting(&rl, &anon);
    assert_eq!(waiter.until, Some(until));
    advance(TTL).await;
    let mut state = rl.state.lock().unwrap();
    state.collect(Instant::now());
    assert_eq!(state.buckets.len(), 1);
    drop(waiter);
    state.collect(Instant::now());
    assert!(state.buckets.is_empty());
}

#[tokio::test(start_paused = true)]
async fn discovered_alias_debits_existing_window() {
    let rl = RateLimiter::new();
    let first = channel(1);
    let mut alias = first.clone();
    alias.pattern.method = reqwest::Method::DELETE;
    let t = Instant::now() + FALLBACK;
    permit(&rl, &first).await.complete(quota("same", 2, t)).unwrap();
    // Even inconsistent, larger Remaining from the provisional request
    // cannot restore (or skip debiting) the first route's shared window.
    permit(&rl, &alias).await.complete(quota("same", 9, t)).unwrap();
    drop(permit(&rl, &alias).await);
    assert_eq!(waiting(&rl, &first).until, Some(t));
    assert_eq!(waiting(&rl, &alias).until, Some(t));
    drop(permit(&rl, &channel(2)).await);
}

#[tokio::test(start_paused = true)]
async fn shared_remap_only_propagates_observed_hash_to_other_auth() {
    let rl = RateLimiter::new();
    let bot = channel(1);
    let mut anon = bot.clone();
    anon.pattern.auth = AuthScope::Anonymous;
    let start = Instant::now();
    for key in [&bot, &anon] {
        permit(&rl, key).await.complete(quota("old", 4, start + FALLBACK)).unwrap();
    }
    let mut f = quota("new", 2, start + FALLBACK);
    f.scope = Scope::Shared;
    f.retry = Some(start + TTL);
    permit(&rl, &bot).await.complete(f).unwrap();
    drop(permit(&rl, &anon).await);
    assert_eq!(Instant::now(), start);
}

#[tokio::test(start_paused = true)]
async fn gc_does_not_redirect_an_expired_override_into_live_parallel_quota() {
    let rl = RateLimiter::new();
    let a = channel(1);
    let b = channel(2);
    let mut alias = b.clone();
    alias.pattern.method = reqwest::Method::PATCH;
    let now = Instant::now();
    permit(&rl, &a).await.complete(quota("default", 4, now + FALLBACK)).unwrap();
    permit(&rl, &b).await.complete(quota("exception", 1, now + FALLBACK)).unwrap();
    advance(FALLBACK).await;
    permit(&rl, &alias)
        .await
        .complete(quota("default", 4, now + TTL + TTL))
        .unwrap();
    let pinned = channel(3);
    let _probe = permit(&rl, &pinned).await;
    advance(TTL).await;
    let cold = permit(&rl, &b).await;
    assert!(
        matches!(&cold.reservation.as_ref().unwrap().source.family,Family::Known(h) if h.as_ref()=="exception")
    );
    assert!(waiting(&rl, &b).until.is_none());
    assert!(waiting(&rl, &pinned).until.is_none());
    flight(&rl, 2);
}

#[tokio::test(start_paused = true)]
async fn delayed_feedback_cannot_seed_next_window_before_probe() {
    let rl = RateLimiter::new();
    let key = channel(1);
    let first = Instant::now() + FALLBACK;
    permit(&rl, &key).await.complete(quota("same", 4, first)).unwrap();
    let old = permit(&rl, &key).await;
    advance(FALLBACK).await;
    assert!(waiting(&rl, &key).bucket.is_some());
    old.complete(quota("same", 4, first + FALLBACK)).unwrap();
    assert_eq!(waiting(&rl, &key).until, Some(first + FALLBACK));
    advance(FALLBACK).await;
    let _probe = permit(&rl, &key).await;
    assert!(waiting(&rl, &key).until.is_none());
}

#[tokio::test(start_paused = true)]
async fn stale_known_response_preserves_mapping_and_longest_cooldown() {
    let rl = RateLimiter::new();
    let key = channel(1);
    let reset = Instant::now() + FALLBACK;
    permit(&rl, &key).await.complete(quota("old", 2, reset)).unwrap();
    let p = permit(&rl, &key).await;
    let stale = permit(&rl, &key).await;
    p.complete(quota("new", 0, reset)).unwrap();
    flight(&rl, 1);
    advance(TTL).await;
    let _ = waiting(&rl, &key); // GC during barrier must preserve old reservation
    let until = Instant::now() + FALLBACK;
    let mut f = quota("old", 4, reset);
    f.hash = None;
    f.scope = Scope::User;
    f.retry = Some(until);
    stale.complete(f).unwrap();
    flight(&rl, 0);
    assert_eq!(waiting(&rl, &key).until, Some(until));
    drop(permit(&rl, &channel(2)).await);
    advance(FALLBACK).await;
    let next = permit(&rl, &key).await;
    assert!(
        matches!(&next.reservation.as_ref().unwrap().source.family,Family::Known(h) if h.as_ref()=="new")
    );
}

#[tokio::test(start_paused = true)]
async fn cancelled_wait_and_global_429_are_scope_local() {
    use std::task::{Context, Waker};
    let rl = RateLimiter::new();
    let first = channel(1);
    let p = permit(&rl, &first).await;
    let until = Instant::now() + TTL;
    {
        let mut waiter = pin!(rl.acquire(&first, until));
        assert!(waiter.as_mut().poll(&mut Context::from_waker(Waker::noop())).is_pending());
    }
    flight(&rl, 1);
    let mut f = quota("hash", 4, until);
    f.scope = Scope::Global;
    f.retry = Some(until);
    p.complete(f).unwrap();
    assert_eq!(waiting(&rl, &channel(2)).until, Some(until));
    let anon = route!(anonymous, POST, "/callback").key;
    drop(permit(&rl, &anon).await);
    flight(&rl, 0);
}
