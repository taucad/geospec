//! Independent ordinary controls frozen before verifier authoring/execution.
//! No producer, third-party oracle or corrupted-certificate controls are used.

use geospec_engine_native_core::certificates::{
    plate_contract::{
        Box3, MaterialWitnesses, PlaneLists, PlateAnalysis, PlateCandidate, PlateCertificate,
        PlateError, Point3, PredicateValues, RationalText, VerificationBinding,
        VerificationRequest, VerifiedPlate,
    },
    plate_syntax::PlateSource,
    plate_verifier::{verify, verify_geometry},
};
use serde_json::{json, Value};

const VERIFIER_SOURCE_HASH: &str =
    include_str!("fixtures/f1-verifier-v7/verifier-source-hash.txt").trim_ascii_end();
const NUMERIC_PROFILE: &str =
    include_str!("fixtures/current-profile-v6/numeric-profile.txt").trim_ascii_end();

fn verifier_source_hash() -> String {
    let value = std::env::var("GEOSPEC_F1_VERIFIER_SOURCE_HASH")
        .unwrap_or_else(|_| VERIFIER_SOURCE_HASH.into());
    assert_eq!(value, VERIFIER_SOURCE_HASH, "stale verifier source binding");
    value
}

/// The definition records keep the workspace paths of the repository they were
/// frozen in: their canonical hash is the verifier source identity the engine
/// emits, so the extraction into taucad/geospec relocates the reads, not the
/// records.
fn relocated_source_path(path: &str) -> String {
    match path.strip_prefix("packages/geospec-engine-native/") {
        Some(rest) => format!("packages/geospec-engine/{rest}"),
        None => path.to_owned(),
    }
}

#[test]
fn v6_definition_kept_the_v5_inventory_and_archives_without_rewriting_v5() {
    let v6 = include_str!("fixtures/current-profile-v6/f1-definition-records.json");
    let v5 = include_str!("fixtures/current-profile-v5/f1-definition-records.json");
    assert_eq!(
        sha256_hex(geospec_engine_native_core::canonicalize(v6.as_bytes()).unwrap()),
        include_str!("fixtures/current-profile-v6/verifier-source-hash.txt").trim_ascii_end()
    );
    assert_eq!(
        sha256_hex(v5),
        include_str!("fixtures/current-profile-v5/verifier-source-hash.txt")
    );
    assert_ne!(v6, v5);
    let v6: Vec<Value> = serde_json::from_str(v6).unwrap();
    let v5: Vec<Value> = serde_json::from_str(v5).unwrap();
    assert_eq!(v6.len(), 45);
    assert_eq!(v6.len(), v5.len());
    let mut archives = 0;
    for (row, old) in v6.iter().zip(&v5) {
        assert_eq!(row["path"], old["path"], "no inventory widening");
        if row["path"].as_str().unwrap().starts_with("crates/") {
            archives += 1;
            assert_eq!(row, old, "unchanged lock-pinned archive authority");
        }
    }
    assert_eq!(archives, 36);
}

/// v7 moves the lock-pinned serde archives past RUSTSEC-2026-0649 and
/// RUSTSEC-2026-0650 (serde_json 1.0.157, serde 1.0.229). The owning sources
/// and every other archive are the ones v6 bound.
#[test]
fn v7_definition_binds_current_source_and_changes_only_the_serde_archives() {
    let current = include_str!("fixtures/f1-verifier-v7/f1-definition-records.json");
    let previous = include_str!("fixtures/current-profile-v6/f1-definition-records.json");
    assert_eq!(
        sha256_hex(geospec_engine_native_core::canonicalize(current.as_bytes()).unwrap()),
        VERIFIER_SOURCE_HASH
    );
    let current: Vec<Value> = serde_json::from_str(current).unwrap();
    let previous: Vec<Value> = serde_json::from_str(previous).unwrap();
    let archives = |rows: &[Value]| -> std::collections::BTreeMap<String, Value> {
        rows.iter()
            .filter(|row| row["path"].as_str().unwrap().starts_with("crates/"))
            .map(|row| {
                (
                    row["path"].as_str().unwrap().to_owned(),
                    row["sha256"].clone(),
                )
            })
            .collect()
    };
    let sources = |rows: &[Value]| -> Vec<String> {
        rows.iter()
            .map(|row| relocated_source_path(row["path"].as_str().unwrap()))
            .filter(|path| !path.starts_with("crates/"))
            .collect()
    };
    let (now, before) = (archives(&current), archives(&previous));
    let removed: Vec<&str> = before
        .keys()
        .filter(|k| !now.contains_key(*k))
        .map(String::as_str)
        .collect();
    let added: Vec<&str> = now
        .keys()
        .filter(|k| !before.contains_key(*k))
        .map(String::as_str)
        .collect();
    assert_eq!(
        removed,
        [
            "crates/ryu-1.0.23.crate",
            "crates/serde-1.0.219.crate",
            "crates/serde_derive-1.0.219.crate",
            "crates/serde_json-1.0.143.crate",
        ]
    );
    assert_eq!(
        added,
        [
            "crates/serde-1.0.229.crate",
            "crates/serde_core-1.0.229.crate",
            "crates/serde_derive-1.0.229.crate",
            "crates/serde_json-1.0.157.crate",
            "crates/syn-3.0.10.crate",
            "crates/zmij-1.0.23.crate",
        ]
    );
    for (path, hash) in &before {
        if let Some(current) = now.get(path) {
            assert_eq!(current, hash, "{path}: unchanged archive authority");
        }
    }
    assert_eq!(sources(&current), sources(&previous), "no source widening");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut bound = 0;
    for row in &current {
        let path = row["path"].as_str().unwrap();
        if path.starts_with("crates/") {
            continue;
        }
        bound += 1;
        let bytes = std::fs::read(root.join(path)).unwrap();
        assert_eq!(
            sha256_hex(bytes),
            row["sha256"],
            "{path}: actual owning source"
        );
    }
    assert_eq!((now.len(), bound), (38, 9));
    let mut changed = current.clone();
    changed[0]["sha256"] = json!("0".repeat(64));
    assert_ne!(
        sha256_hex(serde_json::to_vec(&changed).unwrap()),
        VERIFIER_SOURCE_HASH
    );
}

#[test]
fn current_registry_f1_plan_reaches_independent_verifier_after_fresh_admission() {
    use geospec_engine_native_core::{canonicalize, Engine};

    let controls = controls();
    let row = &controls["controls"][0];
    assert_eq!(row["id"], "target");
    let primary = row["primaryUtf8"].as_str().unwrap().as_bytes();
    assert_eq!(sha256_hex(primary), row["subjectContentHash"]);
    let expected = candidate(&row["analysis"]);
    assert_eq!(expected.predicates, [true; 4]);
    let source = PlateSource::decode(primary.to_vec()).unwrap();
    let definition = verifier_source_hash();
    let mut engine = Engine::new();
    // Only envelope metadata is current-profile authored; geometry stays frozen.
    let admission_request = json!({
        "canonicalProfile": "geospec-jcs-v1", "format": "rational-plate",
        "frame": {"coordinateSystem": "z-up", "outputUnit": "mm", "sourceUnit": "mm"},
        "ingestOptions": {}, "method": "ingestSubject",
        "primaryByteLength": primary.len(), "protocolVersion": 3, "registryVersion": 5,
        "requestId": "current-f1-admission", "resources": []
    });
    let admission: Value = serde_json::from_slice(
        &engine
            .ingest_subject(
                &serde_json::to_vec(&admission_request).unwrap(),
                primary,
                vec![],
            )
            .unwrap(),
    )
    .unwrap();
    let subject_hash = admission["result"]["subject"]["subjectHash"]
        .as_str()
        .unwrap();
    let original: Value =
        serde_json::from_str(row["plans"][0]["canonicalPlanUtf8"].as_str().unwrap()).unwrap();
    let mut request = json!({
        "canonicalProfile": "geospec-jcs-v1", "protocolVersion": 3, "registryVersion": 5,
        "method": "submitClaims", "requestId": "current-f1", "plan": original["plan"]
    });
    request["plan"]["subjects"][0]["subjectHash"] = json!(subject_hash);
    assert_eq!(request["plan"]["claims"], original["plan"]["claims"]);
    let canonical = engine
        .canonical_plan(&serde_json::to_vec(&request).unwrap())
        .unwrap();
    let current: Value = serde_json::from_slice(&canonical).unwrap();
    assert_eq!(current["registryVersion"], 5);
    assert_eq!(current["numericProfile"], NUMERIC_PROFILE);
    let mut stale = current.clone();
    stale["numericProfile"] = json!(include_str!(
        "fixtures/current-profile-v5/numeric-profile.txt"
    ));
    let stale_bytes = canonicalize(&serde_json::to_vec(&stale).unwrap()).unwrap();
    assert_ne!(sha256_hex(&stale_bytes), sha256_hex(&canonical));
    assert!(
        engine.evaluate_plan(&stale_bytes).is_err(),
        "v5 plan cannot enter v6 evaluation"
    );
    let mut observations = Vec::new();
    for registry in [5, 4] {
        let mut plan = current.clone();
        plan["registryVersion"] = json!(registry);
        let bytes = canonicalize(&serde_json::to_vec(&plan).unwrap()).unwrap();
        let binding = VerificationBinding {
            subject_content_hash: sha256_hex(primary),
            subject_hash: subject_hash.into(),
            plan_hash: sha256_hex(&bytes),
            verifier_source_hash: definition.clone(),
        };
        let historical_binding = VerificationBinding {
            verifier_source_hash: include_str!(
                "fixtures/current-profile-v5/verifier-source-hash.txt"
            )
            .into(),
            ..binding.clone()
        };
        assert_ne!(historical_binding.verifier_source_hash, definition);
        assert!(matches!(
            verify(
                VerificationRequest {
                    source: &source,
                    canonical_plan: &bytes,
                    claim_id: row["plans"][0]["claimId"].as_str().unwrap(),
                    subject_slot: "plate",
                    expected_subject_hash: subject_hash,
                    expected_verifier_source_hash: &definition,
                },
                PlateCandidate { binding: &historical_binding, analysis: &expected },
            ),
            Err(PlateError { kind: geospec_engine_native_core::certificates::plate_contract::PlateErrorKind::Unverified, .. })
        ));
        let result = verify(
            VerificationRequest {
                source: &source,
                canonical_plan: &bytes,
                claim_id: row["plans"][0]["claimId"].as_str().unwrap(),
                subject_slot: "plate",
                expected_subject_hash: subject_hash,
                expected_verifier_source_hash: &definition,
            },
            PlateCandidate {
                binding: &binding,
                analysis: &expected,
            },
        );
        let public = engine.evaluate_plan(&bytes);
        observations.push(json!({
            "registryVersion": registry, "canonicalPlanUtf8": String::from_utf8(bytes).unwrap(),
            "independentVerifier": outcome(&result, &expected),
            "publicResult": match public {
                Ok(bytes) => serde_json::from_slice::<Value>(&bytes).unwrap(),
                Err(error) => json!({"errorCode": error.code(), "message": error.to_string()}),
            }
        }));
    }
    let report = json!({"admissionRequest": admission_request, "admission": admission,
        "primarySha256": row["subjectContentHash"], "claimsUnchanged": true,
        "expectedPredicates": row["analysis"]["predicates"], "observations": observations});
    println!("{report}");
    if let Some(output) = std::env::var_os("GEOSPEC_CURRENT_PROFILE_GAP_OUTPUT") {
        std::fs::write(output, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    }
    assert_eq!(
        report["observations"][0]["independentVerifier"]["verified"], true,
        "An admitted registry5/v3 F1 plan must reach its independent verifier"
    );
    assert_eq!(
        report["observations"][0]["publicResult"]["results"][0]["status"], "passed",
        "The same current registry5/v3 plan must pass the public engine"
    );
    assert_eq!(
        report["observations"][1]["independentVerifier"]["verified"], false,
        "The independent verifier must reject the old registry4 envelope"
    );
    assert_eq!(
        report["observations"][1]["publicResult"]["errorCode"],
        "unsupported-version"
    );
    assert_eq!(
        report["observations"][1]["publicResult"]["message"],
        "GeoSpec registry version 4 is incompatible with version 5."
    );
}

use geospec_engine_native_core::sha256_hex;

fn controls() -> Value {
    let bytes = std::env::var_os("GEOSPEC_F1_VERIFIER_CONTROLS").map_or_else(
        || include_bytes!("fixtures/portable-controls/f1-verifier-controls.json").to_vec(),
        |path| std::fs::read(path).unwrap(),
    );
    assert_eq!(
        sha256_hex(&bytes),
        "ac9c8237b8b46bf3af12cfb3db8761eef29c30bfe67ab5e5fb589c7c047f5e84"
    );
    serde_json::from_slice(&bytes).unwrap()
}

fn point(value: &Value) -> Point3 {
    std::array::from_fn(|axis| RationalText(value[axis].as_str().unwrap().into()))
}

fn box_value(value: &Value) -> Box3 {
    Box3 {
        min: point(&value["min"]),
        max: point(&value["max"]),
    }
}

fn candidate(value: &Value) -> PlateAnalysis {
    let measured = &value["measured"];
    let certificate = &value["certificate"];
    let plane = |axis: &str| {
        certificate["planes"][axis]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| RationalText(value.as_str().unwrap().into()))
            .collect()
    };
    let witness = |key: &str| {
        let value = &certificate["materialWitnesses"][key];
        (!value.is_null()).then(|| point(value))
    };
    PlateAnalysis {
        window_count: value["windowCount"].as_u64().unwrap().try_into().unwrap(),
        cell_count: value["cellCount"].as_u64().unwrap().try_into().unwrap(),
        measured: PredicateValues {
            bounds: box_value(&measured["bounds"]),
            material_volume: RationalText(measured["materialVolume"].as_str().unwrap().into()),
            material_in_a: RationalText(measured["materialInA"].as_str().unwrap().into()),
            material_in_b: RationalText(measured["materialInB"].as_str().unwrap().into()),
        },
        predicates: std::array::from_fn(|i| value["predicates"][i].as_bool().unwrap()),
        certificate: PlateCertificate {
            planes: PlaneLists {
                x: plane("x"),
                y: plane("y"),
                z: plane("z"),
            },
            occupied_cells: certificate["occupiedCells"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_u64().unwrap().try_into().unwrap())
                .collect(),
            material_witnesses: MaterialWitnesses {
                a: witness("a"),
                b: witness("b"),
            },
        },
    }
}

fn outcome(result: &Result<VerifiedPlate, PlateError>, expected: &PlateAnalysis) -> Value {
    match result {
        Ok(value) => json!({"verified":true,"predicates":value.predicates,
            "measured":{"bounds":{"min":value.measured.bounds.min.each_ref().map(|v|&v.0),
                "max":value.measured.bounds.max.each_ref().map(|v|&v.0)},
                "materialVolume":value.measured.material_volume.0,
                "materialInA":value.measured.material_in_a.0,"materialInB":value.measured.material_in_b.0},
            "passed":value.measured==expected.measured && value.predicates==expected.predicates}),
        Err(error) => {
            json!({"verified":false,"errorKind":format!("{:?}",error.kind),"message":error.message,"passed":false})
        }
    }
}

fn finish(name: &str, rows: Vec<Value>) {
    let passed = rows.iter().all(|row| {
        row["outcome"]["passed"] == true && row["tamperRejected"].as_bool().unwrap_or(true)
    });
    let report = json!({"test":name,"count":rows.len(),"passed":passed,"observations":rows});
    println!("{report}");
    if let Some(root) = std::env::var_os("GEOSPEC_F1_VERIFIER_EVIDENCE_DIR") {
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            std::path::Path::new(&root).join(format!("{name}.json")),
            serde_json::to_vec_pretty(&report).unwrap(),
        )
        .unwrap();
    }
    assert!(
        passed,
        "{name}: independent full-predicate verifier controls failed; observations preserved"
    );
}

#[test]
fn ordinary_geometry_controls_verify_all_four_predicates() {
    let controls = controls();
    let mut rows = Vec::new();
    for row in controls["controls"].as_array().unwrap() {
        let expected = candidate(&row["analysis"]);
        let source = PlateSource::decode(row["primaryUtf8"].as_str().unwrap().as_bytes().to_vec());
        let result = source.and_then(|source| verify_geometry(&source, &expected));
        rows.push(json!({"id":row["id"],"expected":row["analysis"]["measured"],
            "expectedPredicates":row["analysis"]["predicates"],"outcome":outcome(&result,&expected)}));
    }
    finish("ordinary-geometry-all-four", rows);
}

#[test]
fn ordinary_bound_plans_verify_full_envelope_for_both_polarities() {
    // This trusted definition binding is supplied from the actual reviewed
    // definition closure. It is not a guessed binary hash or execution receipt.
    let definition = verifier_source_hash();
    let controls = controls();
    let mut rows = Vec::new();
    for row in controls["controls"].as_array().unwrap() {
        let expected = candidate(&row["analysis"]);
        let source = PlateSource::decode(row["primaryUtf8"].as_str().unwrap().as_bytes().to_vec());
        for plan in row["plans"].as_array().unwrap() {
            let mut current: Value =
                serde_json::from_str(plan["canonicalPlanUtf8"].as_str().unwrap()).unwrap();
            current["registryVersion"] = json!(5);
            current["numericProfile"] = json!(NUMERIC_PROFILE);
            let current =
                geospec_engine_native_core::canonicalize(&serde_json::to_vec(&current).unwrap())
                    .unwrap();
            let binding = VerificationBinding {
                subject_content_hash: row["subjectContentHash"].as_str().unwrap().into(),
                subject_hash: row["subjectHash"].as_str().unwrap().into(),
                plan_hash: sha256_hex(&current),
                verifier_source_hash: definition.clone(),
            };
            let result = match &source {
                Ok(source) => verify(
                    VerificationRequest {
                        source,
                        canonical_plan: &current,
                        claim_id: plan["claimId"].as_str().unwrap(),
                        subject_slot: plan["subjectSlot"].as_str().unwrap(),
                        expected_subject_hash: row["subjectHash"].as_str().unwrap(),
                        expected_verifier_source_hash: &definition,
                    },
                    PlateCandidate {
                        binding: &binding,
                        analysis: &expected,
                    },
                ),
                Err(error) => Err(error.clone()),
            };
            let tampered_binding = VerificationBinding {
                plan_hash: "0".repeat(64),
                ..binding.clone()
            };
            let tampered = match &source {
                Ok(source) => verify(
                    VerificationRequest {
                        source,
                        canonical_plan: &current,
                        claim_id: plan["claimId"].as_str().unwrap(),
                        subject_slot: plan["subjectSlot"].as_str().unwrap(),
                        expected_subject_hash: row["subjectHash"].as_str().unwrap(),
                        expected_verifier_source_hash: &definition,
                    },
                    PlateCandidate {
                        binding: &tampered_binding,
                        analysis: &expected,
                    },
                ),
                Err(error) => Err(error.clone()),
            };
            rows.push(json!({"id":row["id"],"claimId":plan["claimId"],"polarity":plan["polarity"],
                "planHash":binding.plan_hash,"subjectContentHash":binding.subject_content_hash,
                "subjectHash":binding.subject_hash,"verifierSourceHash":definition,
                "tamperRejected": matches!(tampered, Err(PlateError { kind: geospec_engine_native_core::certificates::plate_contract::PlateErrorKind::Unverified, .. })),
                "expectedPredicates":row["analysis"]["predicates"],"outcome":outcome(&result,&expected)}));
        }
    }
    finish("ordinary-full-envelope-both-polarities", rows);
}
