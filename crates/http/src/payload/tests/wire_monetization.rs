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

use cordion_model::monetization::entitlement::EntitlementOwnerType;

use crate::payload::monetization::entitlement::CreateTestEntitlementPayload;

/// Tests the test entitlement request.
#[test]
fn create_test_entitlement_matches_documented_fields() {
    let request: CreateTestEntitlementPayload = serde_json::from_str(
        r#"{"sku_id": "1158857122189168803", "owner_id": "41771983429993000", "owner_type": 2}"#,
    )
    .unwrap();

    assert_eq!(request.sku_id.get(), 1_158_857_122_189_168_803);
    assert_eq!(request.owner_id, 41_771_983_429_993_000);
    assert_eq!(request.kind, EntitlementOwnerType::USER);

    let value = serde_json::to_value(request).unwrap();
    assert_eq!(value["sku_id"], "1158857122189168803");
    assert_eq!(value["owner_id"], "41771983429993000");
    assert_eq!(value["owner_type"], 2);
}
