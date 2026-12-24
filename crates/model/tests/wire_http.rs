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

//! Wire-format tests for the HTTP API's error and rate limit bodies.

#![allow(clippy::unwrap_used)]

use std::time::Duration;

use cordion_model::http::{
    ErrorDetail, ErrorEntry, ErrorMessages, ErrorResponse, RateLimitResponse,
};

/// Tests a plain JSON error response without field errors.
#[test]
fn error_response_decodes_plain_payload() {
    let error: ErrorResponse =
        serde_json::from_str(r#"{"message": "Invalid authentication token", "code": 50014}"#)
            .unwrap();

    assert_eq!(error.message, "Invalid authentication token");
    assert_eq!(error.code, 50014);
    assert!(error.errors.is_none());

    let value = serde_json::to_value(&error).unwrap();
    assert_eq!(
        value,
        serde_json::json!({"message": "Invalid authentication token", "code": 50014})
    );
    assert!(value.get("errors").is_none());
}

/// Tests the request-level form error example from Discord's documentation.
#[test]
fn error_response_decodes_request_level_errors() {
    let error: ErrorResponse = serde_json::from_str(
        r#"{
            "code": 50035,
            "message": "Invalid Form Body",
            "errors": {
                "_errors": [
                    {
                        "code": "APPLICATION_COMMAND_TOO_LARGE",
                        "message": "Command exceeds maximum size (8000)"
                    }
                ]
            }
        }"#,
    )
    .unwrap();

    let errors = error.errors.as_ref().unwrap();
    let Some(ErrorEntry::Details(details)) = errors.get("_errors") else {
        panic!("expected the request level errors");
    };
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].code, "APPLICATION_COMMAND_TOO_LARGE");
    assert_eq!(details[0].message, "Command exceeds maximum size (8000)");

    let value = serde_json::to_value(&error).unwrap();
    assert_eq!(value["errors"]["_errors"][0]["code"], "APPLICATION_COMMAND_TOO_LARGE");
}

/// Tests the object-level form error example from Discord's documentation.
#[test]
fn error_response_decodes_object_level_errors() {
    let error: ErrorResponse = serde_json::from_str(
        r#"{
            "code": 50035,
            "errors": {
                "access_token": {
                    "_errors": [
                        {"code": "BASE_TYPE_REQUIRED", "message": "This field is required"}
                    ]
                }
            },
            "message": "Invalid Form Body"
        }"#,
    )
    .unwrap();

    let errors = error.errors.as_ref().unwrap();
    let Some(ErrorEntry::Nested(access_token)) = errors.get("access_token") else {
        panic!("expected nested errors for the access token");
    };
    let Some(ErrorEntry::Details(details)) = access_token.get("_errors") else {
        panic!("expected the access token errors");
    };
    assert_eq!(details[0].code, "BASE_TYPE_REQUIRED");
    assert_eq!(details[0].message, "This field is required");
}

/// Tests the array-level form error example from Discord's documentation, which
/// nests two levels deep.
#[test]
fn error_response_decodes_nested_array_errors() {
    let error: ErrorResponse = serde_json::from_str(
        r#"{
            "code": 50035,
            "errors": {
                "activities": {
                    "0": {
                        "platform": {
                            "_errors": [
                                {
                                    "code": "BASE_TYPE_CHOICES",
                                    "message": "Value must be one of ('desktop', 'android', 'ios')."
                                }
                            ]
                        },
                        "type": {
                            "_errors": [
                                {
                                    "code": "BASE_TYPE_CHOICES",
                                    "message": "Value must be one of (0, 1, 2, 3, 4, 5)."
                                }
                            ]
                        }
                    }
                }
            },
            "message": "Invalid Form Body"
        }"#,
    )
    .unwrap();

    let errors = error.errors.as_ref().unwrap();
    let Some(ErrorEntry::Nested(activities)) = errors.get("activities") else {
        panic!("expected nested errors for the activities");
    };
    let Some(ErrorEntry::Nested(first)) = activities.get("0") else {
        panic!("expected nested errors for the first activity");
    };
    assert_eq!(first.len(), 2);

    let details_of = |key: &str| match first.get(key) {
        Some(ErrorEntry::Nested(nested)) => match nested.get("_errors") {
            Some(ErrorEntry::Details(details)) => details,
            _ => panic!("expected the errors of {key:?}"),
        },
        _ => panic!("expected nested errors for {key:?}"),
    };
    assert_eq!(
        details_of("platform")[0].message,
        "Value must be one of ('desktop', 'android', 'ios')."
    );
    assert_eq!(details_of("type")[0].message, "Value must be one of (0, 1, 2, 3, 4, 5).");
}

/// Tests that an error tree round-trips, including a key that carries both its
/// own errors and nested errors.
#[test]
fn error_messages_round_trip_nested_and_own_errors() {
    let errors: ErrorMessages = serde_json::from_value(serde_json::json!({
        "content": {
            "_errors": [{"code": "BASE_TYPE_BAD_LENGTH", "message": "Must be 2000 or fewer characters"}],
            "emoji": {"_errors": [{"code": "BASE_TYPE_CHOICES", "message": "Value must be an emoji"}]}
        }
    }))
    .unwrap();

    let Some(ErrorEntry::Nested(content)) = errors.get("content") else {
        panic!("expected nested errors for the content");
    };
    let mut keys = content.keys();
    assert_eq!(keys.next().map(String::as_str), Some("_errors"));
    assert_eq!(keys.next().map(String::as_str), Some("emoji"));
    assert_eq!(content.len(), 2);

    let value = serde_json::to_value(&errors).unwrap();
    assert_eq!(value["content"]["_errors"][0]["code"], "BASE_TYPE_BAD_LENGTH");
    assert_eq!(value["content"]["emoji"]["_errors"][0]["code"], "BASE_TYPE_CHOICES");

    let decoded: ErrorMessages = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, errors);
}

/// Tests a single error detail round-trip.
#[test]
fn error_detail_round_trips() {
    let detail = ErrorDetail {
        code: "BASE_TYPE_REQUIRED".to_string(),
        message: "This field is required".to_string(),
    };

    let value = serde_json::to_value(&detail).unwrap();
    assert_eq!(
        value,
        serde_json::json!({"code": "BASE_TYPE_REQUIRED", "message": "This field is required"})
    );

    let decoded: ErrorDetail = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, detail);
}

/// Tests the rate limit response example from Discord's documentation.
#[test]
fn rate_limit_response_matches_discord_example() {
    let response: RateLimitResponse = serde_json::from_str(
        r#"{
            "message": "You are being rate limited.",
            "retry_after": 64.57,
            "global": false
        }"#,
    )
    .unwrap();

    assert_eq!(response.message, "You are being rate limited.");
    assert_eq!(response.retry_after, Duration::from_secs_f64(64.57));
    assert!(!response.global);
    assert!(response.code.is_none());

    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["message"], "You are being rate limited.");
    assert_eq!(value["retry_after"], 64.57);
    assert_eq!(value["global"], false);
    assert!(value.get("code").is_none());
}

/// Tests the global rate limit response, which carries an error code.
#[test]
fn rate_limit_response_reads_global_and_code() {
    let response: RateLimitResponse = serde_json::from_str(
        r#"{
            "message": "You are being rate limited.",
            "retry_after": 1336.57,
            "global": true,
            "code": 20028
        }"#,
    )
    .unwrap();

    assert!(response.global);
    assert_eq!(response.code, Some(20028));
    assert_eq!(response.retry_after, Duration::from_secs_f64(1336.57));

    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["global"], true);
    assert_eq!(value["code"], 20028);
}

/// Tests that rate limit durations keep their fractional precision.
#[test]
fn rate_limit_response_round_trips_fractional_seconds() {
    let response = RateLimitResponse {
        message: "The resource is being rate limited.".to_string(),
        retry_after: Duration::from_millis(1_336_570),
        global: false,
        code: None,
    };

    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["retry_after"], 1336.57);

    let decoded: RateLimitResponse = serde_json::from_value(value).unwrap();
    assert_eq!(decoded.retry_after, response.retry_after);
}

/// Tests that a negative rate limit duration is rejected.
#[test]
fn rate_limit_response_rejects_invalid_durations() {
    assert!(
        serde_json::from_str::<RateLimitResponse>(
            r#"{"message": "rate limited", "retry_after": -1, "global": false}"#
        )
        .is_err()
    );
}
