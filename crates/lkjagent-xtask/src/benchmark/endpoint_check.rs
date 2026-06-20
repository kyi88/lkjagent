use std::fs;
use std::path::Path;
use std::time::Duration;

use lkjagent_benchmark::runner::{endpoint_config, EndpointConfig};
use lkjagent_context::model::{Message, Role};
use lkjagent_llm::client::{complete, ClientConfig};
use lkjagent_llm::wire::{Completion, FinishReason};

use super::print_failure;

pub fn run(root: &Path) -> i32 {
    let dotenv = fs::read_to_string(root.join(".env")).ok();
    let config = match endpoint_config(|key| std::env::var(key).ok(), dotenv.as_deref()) {
        Ok(config) => config,
        Err(message) => {
            print_failure(&[
                "benchmark endpoint-check failed".to_string(),
                "exit status: 2".to_string(),
                message,
            ]);
            return 2;
        }
    };
    match check_endpoint(&config) {
        Ok(report) => {
            println!("{report}");
            0
        }
        Err(message) => {
            print_failure(&[
                "benchmark endpoint-check failed".to_string(),
                "exit status: 1".to_string(),
                message,
            ]);
            1
        }
    }
}

fn check_endpoint(config: &EndpointConfig) -> Result<String, String> {
    let completion = complete(&client_config(config), &messages(), 0)
        .map_err(|error| format!("endpoint request failed: {error}"))?;
    Ok(report(config, &completion))
}

fn client_config(config: &EndpointConfig) -> ClientConfig {
    let mut client = ClientConfig::new(&config.endpoint_url, &config.model_label);
    client.api_key = config.api_key.clone();
    client.timeout = Duration::from_secs(config.timeout_seconds);
    client
}

fn messages() -> Vec<Message> {
    vec![
        Message::new(Role::System, "Return one minimal lkjagent action."),
        Message::new(
            Role::User,
            "Return <act><tool>agent.done</tool><summary>endpoint check</summary></act>",
        ),
    ]
}

fn report(config: &EndpointConfig, completion: &Completion) -> String {
    format!(
        "ok endpoint-check\nmodel={}\nendpoint={}\nfinish_reason={}\nusage={}\nact_block={}",
        config.model_label,
        config.endpoint_host,
        finish_reason(&completion.finish_reason),
        usage_status(completion),
        act_status(&completion.content)
    )
}

fn finish_reason(reason: &FinishReason) -> String {
    match reason {
        FinishReason::Stop => "stop".to_string(),
        FinishReason::Length => "length".to_string(),
        FinishReason::Other(value) => value.clone(),
        FinishReason::Missing => "missing".to_string(),
    }
}

fn usage_status(completion: &Completion) -> &'static str {
    let usage = completion.usage;
    if usage.prompt_tokens.is_some()
        || usage.completion_tokens.is_some()
        || usage.cached_prompt_tokens.is_some()
        || usage.total_tokens.is_some()
    {
        "present"
    } else {
        "missing"
    }
}

fn act_status(content: &str) -> &'static str {
    if content.contains("<act>") && content.contains("</act>") {
        "present"
    } else {
        "missing"
    }
}

#[cfg(test)]
mod tests {
    use lkjagent_benchmark::runner::EndpointConfig;

    use crate::benchmark::endpoint_check_test_support::serve_once;

    use super::check_endpoint;

    type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

    #[test]
    fn endpoint_check_uses_runtime_client_shape() -> TestResult<()> {
        let body = concat!(
            r#"{"choices":[{"message":{"content":"<act><tool>agent.done</tool>"#,
            r#"<summary>endpoint check</summary>"},"finish_reason":"stop"}],"#,
            r#""usage":{"prompt_tokens":5,"completion_tokens":3}}"#
        );
        let server = serve_once(200, body)?;
        let report = check_endpoint(&EndpointConfig {
            model_label: "local-model".to_string(),
            endpoint_url: server.base_url.clone(),
            endpoint_host: "127.0.0.1".to_string(),
            api_key: Some("secret-token".to_string()),
            timeout_seconds: 10,
        })?;
        let request = server.recorded()?;

        assert_eq!(request.method, "POST");
        assert_eq!(request.path, "/v1/chat/completions");
        assert_eq!(
            request.authorization.as_deref(),
            Some("Bearer secret-token")
        );
        assert!(request.body.contains("\"model\":\"local-model\""));
        assert!(request.body.contains("\"stop\":[\"</act>\"]"));
        assert!(report.contains("ok endpoint-check"));
        assert!(report.contains("finish_reason=stop"));
        assert!(report.contains("usage=present"));
        assert!(report.contains("act_block=present"));
        Ok(())
    }

    #[test]
    fn endpoint_check_reports_endpoint_failure() -> TestResult<()> {
        let server = serve_once(500, "{\"error\":\"down\"}")?;
        let result = check_endpoint(&EndpointConfig {
            model_label: "local-model".to_string(),
            endpoint_url: server.base_url.clone(),
            endpoint_host: "127.0.0.1".to_string(),
            api_key: None,
            timeout_seconds: 10,
        });
        let _request = server.recorded()?;

        assert!(matches!(result, Err(message) if message.contains("endpoint request failed")));
        Ok(())
    }
}
