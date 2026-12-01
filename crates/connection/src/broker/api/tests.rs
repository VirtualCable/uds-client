// BSD 3-Clause License
// Copyright (c) 2026, Virtual Cable S.L.
// All rights reserved.
// Authors: Adolfo Gómez, dkmaster at dkmon dot com

use super::*;

use shared::log;

use mockito::Server;

const PRIVATE_KEY_1024_TESTING: &str = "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";

const PUBLIC_KEY_1024_TESTING: &str = "c+WBP8AhYESUUdWB5ORCi0Q8rFotDlwSSGHIuhib0FXJ2TyQEjO7FHE7EtufOwPCoaGXahp4TmNO\
    DbYh3CoJn2FxYzJ/5Hle4YmeKTN9elMV0MwlyhRd/hjGAGInSXFZ2LI02vChy2kBG0SNESwDCXVB\
    KxVzeXh23NDHike9+IG5l6VPOJWnipQvEeJZQ1cxZGZGgvAimMpigVQsHIsh9aQS5hcm0CNVu2FG\
    /PF/1be2+xLHlkeBmZWH7cLKd5ANM3wkkuq710NO4cOIJ0aS9uKkMpFR4AlKW1I9JQK1oDQEdhKT\
    ZJwJXDS/OUgBwNd9+3qq2rpaXzdMOOZF2MNdkZiDxDas7smIfDPF1yG0owuhn5QbBHo3EoQAJJg0\
    ilm2IZF97FU046k3aiBzLKQodFyUPAehAgKLZUeu2tQiCyCxt9U6btS5AQtvoYcLJzMiX0kRF+Ym\
    3FYCqxNPufBadpzAekC48rFgYXZhatg+/HcGz/Mzo1F2xkmGGCM2poB5X+srEQRpVrB8baB8/kuI\
    7dln2vbNGLqg3uFis0aVkEZaTwHNmRlyWdMXIyXA0TVJkMERryJ29+JoQLcxhtCpaEwPzGlODmN6\
    LMqD+1JDWcgh1dl6mGxq4oKcLmZd00mFaAlFB0lPlUZR/FegvKFDnbNHRDrJ1bRlboII1hO+k6Y5\
    MoljT/PPMFyJD9lAlnSX7aZJrJcJ08QypNdaAulbrzS51tp3NipOuoQ8imWz/tVkrFmDhXwMZGGq\
    lONl3GPIfvaw1dFQrhKdwoCc/lFF1KkK7+goiHZUGZZx/hCpbPpzo8NEohhHFbUa/vqoGWuJqFsz\
    aZdEm+ZbhPWrlorOEtCT4TE/P+kNUDqbFbdiTqJl6pNKlymBzuLJN4ktf7aRqxCKeMxCetnMZtGB\
    w5odoUl5Zpwqs8syZpU+bjEUOBp21yRl+pkWRkqDKap4gbGKy9fJ1TB2GYhMSwMCf+Z1UxF9uoKc\
    TCy33OHKdtl20/CeBDlbmWFCOERMJPqF9DacQWKqFGUlBoDKrWmuCBpsy5oOrdt86PGl25qBzUNf\
    M2sVRUO5nsgqtiihJpJE4JMzF7UYmFobRnSULMOlStSZZduhNVS9iImvfjEyXxoRwDIkFgCkJkuV\
    rJzILBk19uWL/ckA9HhOjgMW+agTjqTBdhab4SyYB+GtMonHccN49PXDhPFsMofL6AJmPwyyL8VU\
    aTiR8mN31WNIHFSCclVosMBDYkRKCnylVvlt4eIleECWz4VtOoNCgzStFgQuGGF/lmSxj5NJa7i7\
    F2sOTqJjNRGRj9kBMJdH/ycllGA9Y3ZQwSxBcLyaa1Y+GNtf1WDIN4E8ytuV7xA4vYMXFBkJkgZ0\
    nMB8Fgt5JWQWZXoHoSZlKko/vNVRlmuMHYddi5NPcoLAXxsHfBFSMVd3ctKlR6fL4zyskmrIVbZM\
    twkMt0m4iQIWtLMpzRhNSnTOnisv8TMhkpZUToNDtDIY11akDaOovkLJfzKkP8uyF/IIGXZOwzwP\
    Daav4aSbYlGsTEe7IthC22WYbqAuNUe6yCS2CEgNeqgdbhgWAA2j+RZ0m3gAWeM+gtc+M+eketiE\
    40VIfFWoz2SgPsYZKiUclVOKkpSN3oYWC1OtJRNTspRrbIRDcOfI3pSw2zAeu9eiYIcN+zUu0qgH\
    Hbofc+y9SCkYpFKONUVeuNGrJeozD3zAIVOURBYhtqlzgCWTvpCODtUPfAlQI9MVljC6C4A1noCX\
    AcOioTxRkduixds+cCBU58VSNFmKkoAWGlZNfnukmPMaq+EIP3YvkpN5w2cDV5A4DLYFNZYmPMyy\
    LsOza+cD3laJayKG3YMwR5HNI6h3eFiatGo+zBeKUTCC8bIAbqO/3FcI9UJe4xomSYl+k7hsBoPO\
    iYSMDzkjWqfNEEI1AKdbcAigokCXj9FaunbD42vJFHyf/tODNEUQnRGeBDt7kDIJdPLGDlmC7qm6\
    SyQ70Os1hcxrt0WontuMGIcQ0OCkNETDexVITraJnUnNRtWs+mmid7BMUyZ5ilquqfcIw/WIp9DS\
    wPdmUrvJwSWDjGL+aouoeOndeuCbqDwfvzQ1NH4=";

const TICKET_RESPONSE_JSON: &str = r#"{"result": {"algorithm":"MLKEM1024-AES-256-GCM","ciphertext":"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","data":"ef/+iP+odg9SNplO/FyHa63L8aU0YPmy9+9PvNAcsgFl/4TffFfqS2HecalYQkrZwNZyJhkmcFhsbGDZkTUoymilsgni3pVZUikSNbgUkkBKM+u7M8yaBcs2ofUIdyflr3BKqrdHXJKDdy5xu40gEMHGQElu92J7/cLA4hPd4h7LLFm6qsddgK565P1kZ19mPpLzlTaYGedW0fDyDP2zgRLBgzl+Zea9V++lnrPp8Pgq4kxWu7VbQafUmkH4q48mhnKZ3oiY1Ze+t/BB11vNhFAxoQltDqUndPtVGN2JRE20UOtW/2EwhhQPMe6cbFKIAxI8xBKV1oANOUW0dowcxPdmFap+DKG3rIUYRMtRzpzvOg5VLj9t2oyJ/l7kEBsRGoAb+jnkEu8em6IBcbvgFfjkdAjFYeatlaEMRzAnh0Zje8ZETJKVbgPrCtG/8eEg6O+8EiXPmbPj4ceVXkkVFeVcrZGh+2D+IDFbaLdkrQIWQTZ7T9XpgYyuNs7oafBtT3jIMN0OgnkO8Z/nesWmN9w="}}"#;
const TICKET_ID: &str = "c6s9FAa5fhb854BVMckqUBJ4hOXg2iE5i1FYPCuktks4eNZD";

fn get_keypair() -> Result<([u8; PRIVATE_KEY_SIZE], [u8; PUBLIC_KEY_SIZE])> {
    let kem_private_key_bytes = general_purpose::STANDARD
        .decode(PRIVATE_KEY_1024_TESTING)
        .map_err(|e| anyhow::format_err!("Failed to decode base64 KEM private key: {}", e))?;
    let kem_private_key_bytes: [u8; PRIVATE_KEY_SIZE] = kem_private_key_bytes
        .try_into()
        .map_err(|_| anyhow::format_err!("Invalid KEM private key size"))?;
    let kem_public_key_bytes = general_purpose::STANDARD
        .decode(PUBLIC_KEY_1024_TESTING)
        .map_err(|e| anyhow::format_err!("Failed to decode base64 KEM public key: {}", e))?;
    let kem_public_key_bytes: [u8; PUBLIC_KEY_SIZE] = kem_public_key_bytes
        .try_into()
        .map_err(|_| anyhow::format_err!("Invalid KEM public key size"))?;
    Ok((kem_private_key_bytes, kem_public_key_bytes))
}

// Helper to create a ServerRestApi pointing to mockito server
// Helper to create a mockito server and a ServerRestApi pointing to it
async fn setup_server_and_api() -> (mockito::ServerGuard, UdsBrokerApi) {
    log::setup_logging("debug", log::LogType::Test);

    let server = Server::new_async().await;
    let url = server.url() + "/"; // For testing, our base URL will be the mockito server

    log::info!("Setting up mock server and API client");
    let api = UdsBrokerApi::new(&url, None, true);
    // Pass the base url (without /ui) to the API
    (server, api)
}

#[tokio::test]
async fn test_get_version() {
    log::setup_logging("debug", log::LogType::Test);
    let (mut server, api) = setup_server_and_api().await;
    let result = types::BrokerResponse::<types::Version> {
        result: Some(types::Version {
            available_version: "5.0.0".to_string(),
            required_version: "4.0.0".to_string(),
            client_link: "https://example.com/client".to_string(),
        }),
        error: None,
    };
    let _m = server
        .mock("GET", "/")
        .match_header("content-type", "application/json")
        .with_body(serde_json::to_string(&result).unwrap())
        .with_status(200)
        .create_async()
        .await;
    let response = api.get_version_info().await;
    assert!(response.is_ok(), "Get version info failed: {:?}", response);
    let version = response.unwrap();
    assert_eq!(version.available_version, "5.0.0");
    assert_eq!(version.required_version, "4.0.0");
    assert_eq!(version.client_link, "https://example.com/client");
}

#[tokio::test]
async fn test_get_script() {
    log::setup_logging("debug", log::LogType::Test);
    let (mut server, api) = setup_server_and_api().await;
    let (privk, pubk) = get_keypair().unwrap();
    let api = api.with_keys(privk, pubk);
    let _m = server
        .mock(
            "POST",
            mockito::Matcher::Regex(format!(r"^/{}/ticket", TICKET_ID)),
        )
        .match_header("content-type", "application/json")
        .with_body(TICKET_RESPONSE_JSON)
        .with_status(200)
        .create_async()
        .await;
    let response = api.get_script(TICKET_ID, "scrabler").await;
    assert!(response.is_ok(), "Get script failed: {:?}", response);
    let script = response.unwrap();
    assert_eq!(script.script_type, types::ScriptType::Javascript);
}

#[tokio::test]
async fn test_get_script_fails() {
    log::setup_logging("debug", log::LogType::Test);
    let (mut server, api) = setup_server_and_api().await;
    let result = r#"{"error": {"message": "Test error", "is_retryable": false, "percent": 0}}"#;
    let _m = server
        .mock(
            "POST",
            mockito::Matcher::Regex(format!(r"^/{}/ticket", TICKET_ID)),
        )
        .match_header("content-type", "application/json")
        .with_body(result)
        .with_status(200)
        .create_async()
        .await;
    let response = api.get_script(TICKET_ID, "scrabler").await;
    assert!(
        response.is_err(),
        "Get script succeeded unexpectedly: {:?}",
        response
    );
    let err = response.err().unwrap();
    assert_eq!(err.message, "Test error".to_string());
    assert!(!err.is_retryable());
}

#[tokio::test]
async fn test_send_logs() {
    log::setup_logging("debug", log::LogType::Test);
    let (mut server, api) = setup_server_and_api().await;
    let _m = server
        .mock("POST", "/logs")
        .match_header("content-type", "application/json")
        .with_status(200)
        .create_async()
        .await;
    let response = api
        .send_log(TICKET_ID, "DEBUG This is a test log message")
        .await;
    assert!(response.is_ok(), "Send logs failed: {:?}", response);
}

#[tokio::test]
async fn test_request_rdp_sign() {
    log::setup_logging("debug", log::LogType::Test);
    let (mut server, api) = setup_server_and_api().await;
    let (privk, pubk) = get_keypair().unwrap();
    let api = api.with_keys(privk, pubk);

    let ticket_id = TICKET_ID;
    let rdp_string = "some_unique_rdp_string_to_sign";
    let expected_signed_rdp = "SIGNED_RDP_STRING_FOR_TESTING_XYZ123";

    let result = types::BrokerResponse::<String> {
        result: Some(expected_signed_rdp.to_string()),
        error: None,
    };

    let _m = server
        .mock(
            "POST",
            mockito::Matcher::Regex(format!(r"/{}/rdp_sign", TICKET_ID)),
        )
        .match_header("content-type", "application/json")
        .with_body(serde_json::to_string(&result).unwrap())
        .with_status(200)
        .create_async()
        .await;

    let response = api.request_rdp_sign(ticket_id, rdp_string).await;
    assert!(response.is_ok(), "Request RDP sign failed: {:?}", response);
    let signed_rdp = response.unwrap();
    assert_eq!(signed_rdp, expected_signed_rdp);
}
