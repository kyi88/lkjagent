#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointConfig {
    pub model_label: String,
    pub endpoint_url: String,
    pub endpoint_host: String,
    pub api_key: Option<String>,
    pub timeout_seconds: u64,
}

const DEFAULT_TIMEOUT_SECONDS: u64 = 180;

pub fn endpoint_config<F>(env: F, dotenv: Option<&str>) -> Result<EndpointConfig, String>
where
    F: Fn(&str) -> Option<String>,
{
    let model = env_value(&env, dotenv, "LKJAGENT_MODEL");
    let endpoint = env_value(&env, dotenv, "LKJAGENT_ENDPOINT_URL");
    let api_key = env_value(&env, dotenv, "LKJAGENT_API_KEY");
    let timeout_seconds = timeout_seconds(&env, dotenv)?;
    match (model, endpoint) {
        (Some(model_label), Some(endpoint_url)) => Ok(EndpointConfig {
            model_label,
            endpoint_url: endpoint_url.clone(),
            endpoint_host: summarize_host(&endpoint_url),
            api_key,
            timeout_seconds,
        }),
        _ => Err(
            "endpoint configuration missing: set LKJAGENT_MODEL and LKJAGENT_ENDPOINT_URL"
                .to_string(),
        ),
    }
}

fn env_value<F>(env: &F, dotenv: Option<&str>, key: &str) -> Option<String>
where
    F: Fn(&str) -> Option<String>,
{
    env(key)
        .and_then(non_empty)
        .or_else(|| dotenv.and_then(|text| dotenv_value(text, key)))
}

fn dotenv_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let mut trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            None
        } else {
            trimmed = trimmed
                .strip_prefix("export ")
                .unwrap_or(trimmed)
                .trim_start();
            let (name, value) = trimmed.split_once('=')?;
            if name.trim() == key {
                non_empty(unquote(value.trim()).to_string())
            } else {
                None
            }
        }
    })
}

fn timeout_seconds<F>(env: &F, dotenv: Option<&str>) -> Result<u64, String>
where
    F: Fn(&str) -> Option<String>,
{
    let Some(value) = env_value(env, dotenv, "LKJAGENT_ENDPOINT_TIMEOUT_SECONDS") else {
        return Ok(DEFAULT_TIMEOUT_SECONDS);
    };
    let parsed = value
        .parse::<u64>()
        .map_err(|error| format!("LKJAGENT_ENDPOINT_TIMEOUT_SECONDS: {error}"))?;
    if parsed == 0 {
        Err("LKJAGENT_ENDPOINT_TIMEOUT_SECONDS: must be positive".to_string())
    } else {
        Ok(parsed)
    }
}

fn unquote(value: &str) -> &str {
    if value.len() < 2 {
        return value;
    }
    if let Some(stripped) = value
        .strip_prefix('"')
        .and_then(|text| text.strip_suffix('"'))
    {
        stripped
    } else if let Some(stripped) = value
        .strip_prefix('\'')
        .and_then(|text| text.strip_suffix('\''))
    {
        stripped
    } else {
        value
    }
}

fn non_empty(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn summarize_host(url: &str) -> String {
    let without_scheme = url
        .split_once("://")
        .map_or(url, |(_, rest)| rest)
        .split('/')
        .next()
        .unwrap_or(url);
    without_scheme
        .rsplit('@')
        .next()
        .unwrap_or(without_scheme)
        .to_string()
}
