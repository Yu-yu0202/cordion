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

use reqwest::header::AUTHORIZATION;
use reqwest::{Response, StatusCode};
use serde::de::DeserializeOwned;
use tokio::time::{Instant, timeout_at};

use super::HttpClient;
use super::error::HttpError;
use super::replay::ReplayableRequest;
use super::version::ApiVersion;
use crate::rate_limiter::feedback::{Feedback, Scope};
use crate::route::{AuthScope, Route, RoutePartition};

impl<V: ApiVersion> HttpClient<V> {
    /// Executes an HTTP request using the default route partition.
    #[inline]
    pub(crate) async fn execute(
        &self,
        route: Route,
        request: impl ReplayableRequest,
    ) -> Result<Response, HttpError> {
        self.execute_with_partition(route, request, || RoutePartition::Default).await
    }

    /// Executes an HTTP request and deserializes its response as JSON.
    #[inline]
    pub(crate) async fn execute_json<T: DeserializeOwned>(
        &self,
        route: Route,
        request: impl ReplayableRequest,
    ) -> Result<T, HttpError> {
        self.execute(route, request)
            .await?
            .json::<T>()
            .await
            .map_err(HttpError::transport)
    }

    /// Executes an HTTP request and discards its response body.
    #[inline]
    pub(crate) async fn execute_empty(
        &self,
        route: Route,
        request: impl ReplayableRequest,
    ) -> Result<(), HttpError> {
        self.execute(route, request).await.map(|_| ())
    }

    /// Executes an HTTP request with dynamic route partition classification.
    ///
    /// Handles rate-limit feedback and recovers the request for subsequent
    /// attempts when Discord returns HTTP 429.
    ///
    /// All attempts, rate-limit waits, and request recovery operations
    /// share a single deadline.
    pub(crate) async fn execute_with_partition<R: ReplayableRequest>(
        &self,
        mut route: Route,
        mut request: R,
        mut classify: impl FnMut() -> RoutePartition,
    ) -> Result<Response, HttpError> {
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut retries = 0;

        loop {
            route = route.with_partition(classify());

            let mut permit = self.inner.limiter.acquire(&route.key, deadline).await?;

            if route.key.pattern.partition != classify() {
                drop(permit);
                continue;
            }

            let (mut attempt, pending) = request.prepare()?;

            if route.key.pattern.auth == AuthScope::Bot {
                let _ =
                    attempt.headers_mut().insert(AUTHORIZATION, self.inner.authorization.clone());
            } else {
                let _ = attempt.headers_mut().remove(AUTHORIZATION);
            }

            let mut response = timeout_at(deadline, self.inner.client.execute(attempt))
                .await
                .map_err(|_| HttpError::Deadline)?
                .map_err(HttpError::transport)?;

            let received = Instant::now();
            let status = response.status();

            let mut feedback = Feedback::headers(response.headers(), received);

            if status != StatusCode::TOO_MANY_REQUESTS {
                feedback.retry = None;
                permit.complete(feedback)?;

                if status.is_success() {
                    return Ok(response);
                }

                let bytes = match timeout_at(deadline, limited_body(&mut response)).await {
                    Ok(Ok(bytes)) => bytes,
                    _ => None,
                };

                return Err(HttpError::from_response(status.as_u16(), bytes.as_deref()));
            }

            let (valid, bytes) = if feedback.retry.is_some() && feedback.scope != Scope::Unknown {
                permit.complete(feedback)?;

                let bytes = match timeout_at(deadline, limited_body(&mut response)).await {
                    Ok(Ok(bytes)) => bytes,
                    _ => None,
                };

                (true, bytes)
            } else {
                permit.begin_429(feedback)?;

                let headers = response.headers().clone();

                let mut feedback = Feedback::headers(&headers, received);

                let bytes = timeout_at(deadline, limited_body(&mut response))
                    .await
                    .map_err(|_| HttpError::Deadline)??;

                if let Some(ref bytes) = bytes {
                    feedback.body(bytes, received);
                }

                let valid = feedback.retry.is_some();

                permit.complete(feedback)?;

                (valid, bytes)
            };

            if !valid || retries >= 5 {
                return Err(HttpError::from_response(status.as_u16(), bytes.as_deref()));
            }

            drop(response);

            request = timeout_at(deadline, R::recover(pending))
                .await
                .map_err(|_| HttpError::Deadline)??
                .ok_or_else(|| HttpError::from_response(status.as_u16(), bytes.as_deref()))?;

            retries += 1;
        }
    }
}

async fn limited_body(response: &mut Response) -> Result<Option<Vec<u8>>, HttpError> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(HttpError::transport)? {
        if chunk.len() > 16 * 1024 - bytes.len() {
            return Ok(None);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use std::sync::Arc;

    use cordion_model::channel::ChannelId;
    use cordion_model::message::MessageId;
    use reqwest::Request;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    use super::*;
    use crate::client::HttpClientOptions;
    use crate::client::version::V10;
    use crate::route::{RoutePartition, route};

    const BODY_ONLY: &str = "429 Too Many Requests\r\n\r\n{\"retry_after\":0,\"global\":false}";
    const HEADERS: &str =
        "429 Too Many Requests\r\nRetry-After: 0\r\nX-RateLimit-Scope: user\r\n\r\n";

    async fn send(
        responses: Vec<&'static str>,
        anonymous: bool,
        multipart: bool,
    ) -> Result<(), HttpError> {
        let client = HttpClient::<V10>::new("fixture-token", HttpClientOptions::DEFAULT).unwrap();
        assert!(!format!("{client:?}").contains("fixture-token"));
        assert!(Arc::ptr_eq(&client.inner, &client.clone().inner));
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/private-segment", listener.local_addr()?);
        let server = tokio::spawn(async move {
            for response in responses {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut reader = BufReader::new(&mut socket);
                let mut line = String::new();
                let mut bot = false;
                loop {
                    line.clear();
                    assert_ne!(reader.read_line(&mut line).await.unwrap(), 0);
                    if line == "\r\n" {
                        break;
                    }
                    if line.to_ascii_lowercase().starts_with("authorization:") {
                        assert_eq!(
                            line.trim().split_once(':').unwrap().1.trim(),
                            "Bot fixture-token"
                        );
                        bot = true;
                    }
                }
                assert_ne!(bot, anonymous);
                // EOF delimits the body; close the connection for each attempt.
                socket.write_all(format!("HTTP/1.1 {response}").as_bytes()).await.unwrap();
            }
        });
        let route = if anonymous {
            route!(anonymous, POST, "/mock")
        } else {
            route!(POST, "/mock")
        };
        let mut builder = client.inner.client.post(url).header("authorization", "discard-me");
        if multipart {
            builder = builder.multipart(reqwest::multipart::Form::new().text("part", "value"));
        }
        let request = builder.build().unwrap();
        if multipart {
            assert!(request.try_clone().is_none());
        }
        let result = client
            .execute_with_partition(route, request, || RoutePartition::Default)
            .await
            .map(|_| ());
        tokio::time::timeout(Duration::from_secs(5), server).await.unwrap().unwrap();
        result
    }

    #[tokio::test]
    async fn json_only_429_replays_with_anonymous_auth() {
        send(vec![BODY_ONLY, "204 No Content\r\n\r\n"], true, false).await.unwrap();
    }

    #[tokio::test]
    async fn transport_error_retains_a_source_without_exposing_the_request_url() {
        let client = HttpClient::<V10>::new("fixture", HttpClientOptions::DEFAULT).unwrap();
        let request = Request::new(
            reqwest::Method::GET,
            "ftp://example.invalid/private-token".parse().unwrap(),
        );
        let error = client
            .execute_with_partition(route!(GET, "/mock"), request, || RoutePartition::Default)
            .await
            .unwrap_err();
        assert!(matches!(error, HttpError::Transport(_)));
        let transport = std::error::Error::source(&error).unwrap();
        let source = transport.source().unwrap();
        assert!(!format!("{source} {error:?}").contains("private-token"));
    }

    #[tokio::test(start_paused = true)]
    async fn blocked_delete_crosses_partition_without_resetting_deadline() {
        use std::task::{Context, Waker};
        let client = HttpClient::<V10>::new("fixture", HttpClientOptions::DEFAULT).unwrap();
        let channel_id = ChannelId::new(1);
        let message_id = MessageId::new(1);
        let route =
            route!(DELETE, "/channels/{channel_id}/messages/{message_id}", Channel(channel_id));
        let young = route.key.clone();
        let mut old = young.clone();
        old.pattern.partition = RoutePartition::DeleteOldMessage;
        let start = Instant::now();
        let deadline = start + Duration::from_secs(60);
        let young_probe = client.inner.limiter.acquire(&young, deadline).await.unwrap();
        let _old_probe = client.inner.limiter.acquire(&old, deadline).await.unwrap();
        let request = client.inner.client.delete("http://127.0.0.1:1").build().unwrap();
        let threshold =
            std::time::UNIX_EPOCH + Duration::from_millis(message_id.timestamp() + 14 * 86_400_000);

        let mut send = std::pin::pin!(client.execute_with_partition(route, request, || {
            let elapsed = Instant::now() - start;

            RoutePartition::delete_message(message_id, threshold + elapsed)
        }));
        assert!(send.as_mut().poll(&mut Context::from_waker(Waker::noop())).is_pending());
        tokio::time::advance(Duration::from_secs(10)).await;
        drop(young_probe);
        assert!(matches!(send.await, Err(HttpError::Deadline)));
        assert_eq!(Instant::now(), deadline);
    }

    #[tokio::test]
    async fn retry_budget_and_unreplayable_body() {
        for (responses, multipart) in [(vec![HEADERS; 6], false), (vec![HEADERS], true)] {
            assert!(matches!(
                send(responses, false, multipart).await,
                Err(HttpError::Response { status: 429, .. })
            ));
        }
    }

    #[tokio::test]
    async fn cancellation_during_send_releases_probe_to_clone() {
        let client = HttpClient::<V10>::new("fixture", HttpClientOptions::DEFAULT).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let task = {
            let client = client.clone();
            tokio::spawn(async move {
                let request = client.inner.client.get(url).build().unwrap();
                client
                    .execute_with_partition(route!(GET, "/pending"), request, || {
                        RoutePartition::Default
                    })
                    .await
            })
        };
        let (socket, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
            .await
            .unwrap()
            .unwrap();
        let mut line = String::new();
        let mut reader = BufReader::new(socket);
        assert!(reader.read_line(&mut line).await.unwrap() > 0);
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        let key = route!(GET, "/pending").key;
        drop(
            client
                .inner
                .limiter
                .acquire(&key, Instant::now() + Duration::from_secs(1))
                .await
                .unwrap(),
        );
    }

    #[tokio::test]
    async fn invalid_deadlines_and_non_429_are_terminal() {
        for (wire, status) in [
            ("429 Too Many Requests\r\n\r\n{\"retry_after\":-1}", 429),
            ("401 Unauthorized\r\n\r\n", 401),
            ("403 Forbidden\r\n\r\n", 403),
            ("404 Not Found\r\n\r\n", 404),
            ("502 Bad Gateway\r\n\r\n", 502),
            ("302 Found\r\nLocation: /private-segment\r\n\r\n", 302),
        ] {
            assert!(
                matches!(send(vec![wire],false,false).await, Err(HttpError::Response { status: s, .. }) if s == status)
            );
        }
    }
}
