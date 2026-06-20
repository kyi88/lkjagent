use lkjagent_benchmark::runner::endpoint_config;

#[test]
fn endpoint_config_fails_without_model_and_url() {
    let result = endpoint_config(|_| None, None);

    assert_eq!(
        result,
        Err(
            "endpoint configuration missing: set LKJAGENT_MODEL and LKJAGENT_ENDPOINT_URL"
                .to_string()
        )
    );
}

#[test]
fn endpoint_config_reads_dotenv_and_redacts_to_host() {
    let dotenv = "\
export LKJAGENT_MODEL='local'
LKJAGENT_ENDPOINT_URL=\"http://user:pass@example:8080/v1\"
LKJAGENT_API_KEY=secret
LKJAGENT_ENDPOINT_TIMEOUT_SECONDS=12
";
    let config = endpoint_config(|_| None, Some(dotenv));

    assert_eq!(
        config,
        Ok(lkjagent_benchmark::runner::EndpointConfig {
            model_label: "local".to_string(),
            endpoint_url: "http://user:pass@example:8080/v1".to_string(),
            endpoint_host: "example:8080".to_string(),
            api_key: Some("secret".to_string()),
            timeout_seconds: 12,
        })
    );
}

#[test]
fn endpoint_config_env_overrides_dotenv_and_defaults_timeout() {
    let dotenv = "\
LKJAGENT_MODEL=dotenv
LKJAGENT_ENDPOINT_URL=http://dotenv:8080
LKJAGENT_ENDPOINT_TIMEOUT_SECONDS=44
";
    let config = endpoint_config(
        |key| match key {
            "LKJAGENT_MODEL" => Some("env-model".to_string()),
            "LKJAGENT_ENDPOINT_URL" => Some("http://env:9000".to_string()),
            _ => None,
        },
        Some(dotenv),
    );

    assert_eq!(
        config,
        Ok(lkjagent_benchmark::runner::EndpointConfig {
            model_label: "env-model".to_string(),
            endpoint_url: "http://env:9000".to_string(),
            endpoint_host: "env:9000".to_string(),
            api_key: None,
            timeout_seconds: 44,
        })
    );
}

#[test]
fn endpoint_config_rejects_invalid_timeout() {
    let dotenv = "\
LKJAGENT_MODEL=local
LKJAGENT_ENDPOINT_URL=http://localhost:1234
LKJAGENT_ENDPOINT_TIMEOUT_SECONDS=nope
";

    let result = endpoint_config(|_| None, Some(dotenv));

    assert!(matches!(
        result,
        Err(message) if message.contains("LKJAGENT_ENDPOINT_TIMEOUT_SECONDS")
    ));
}
