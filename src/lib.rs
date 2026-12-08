use extism_pdk::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Config {
    api_key: Option<String>,
}

#[derive(Deserialize)]
struct Input {
    to: String,
    subject: String,
    text: String,
    from_email: Option<String>,
    from_name: Option<String>,
    config: Config,
}

#[derive(Serialize)]
struct Output {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn fail(reason: &str) -> FnResult<Json<Output>> {
    Ok(Json(Output { ok: false, error: Some(reason.to_string()) }))
}

/// `Name <address>`, with the characters that would break the header taken out.
fn sender(email: &str, name: Option<&str>) -> String {
    let clean = |s: &str| s.chars().filter(|c| !c.is_control() && !matches!(c, '<' | '>' | '"')).collect::<String>();
    match name.map(clean).filter(|n| !n.trim().is_empty()) {
        Some(n) => format!("{} <{}>", n.trim(), clean(email).trim()),
        None => clean(email).trim().to_string(),
    }
}

/// What to tell the owner for each answer of Resend. The message itself is never repeated:
/// it can hold sign-in codes and reset links.
fn explain(status: u16, body: &[u8]) -> String {
    let detail = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|v| v.get("message").and_then(Value::as_str).map(|m| m.chars().take(200).collect::<String>()));
    match status {
        401 | 403 => "Resend refused the API key. Check that it is correct and allowed to send.".to_string(),
        400 | 422 => format!("Resend rejected the message{}", detail.map(|d| format!(": {d}")).unwrap_or_default()),
        429 => "Resend is limiting requests. Try again in a moment.".to_string(),
        500..=599 => "Resend is unavailable right now. Try again later.".to_string(),
        other => format!("Resend answered with HTTP {other}"),
    }
}

#[plugin_fn]
pub fn send_email(Json(input): Json<Input>) -> FnResult<Json<Output>> {
    let Some(key) = input.config.api_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) else {
        return fail("The Resend API key is not set.");
    };
    let Some(from_email) = input.from_email.as_deref().filter(|e| e.contains('@')) else {
        return fail("Set the sender e-mail in the store's e-mail settings.");
    };

    let body = json!({
        "from": sender(from_email, input.from_name.as_deref()),
        "to": [input.to],
        "subject": input.subject,
        "text": input.text,
    });
    let req = HttpRequest::new("https://api.resend.com/emails")
        .with_method("POST")
        .with_header("Authorization", format!("Bearer {key}"))
        .with_header("Content-Type", "application/json");
    let res = match http::request::<Vec<u8>>(&req, Some(body.to_string().into_bytes())) {
        Ok(res) => res,
        Err(_) => return fail("Could not reach Resend. Check the store's network access."),
    };
    if res.status_code() >= 300 {
        return fail(&explain(res.status_code(), &res.body()));
    }
    Ok(Json(Output { ok: true, error: None }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sender_is_safe_in_a_header() {
        assert_eq!(sender("loja@x.com", Some("Loja \"X\"\r\n")), "Loja X <loja@x.com>");
        assert_eq!(sender("loja@x.com", None), "loja@x.com");
        assert_eq!(sender("loja@x.com", Some("  ")), "loja@x.com");
    }

    #[test]
    fn errors_are_clear_and_do_not_echo_the_message() {
        assert!(explain(401, b"{}").contains("API key"));
        assert!(explain(422, br#"{"message":"Invalid `to` field"}"#).contains("Invalid `to` field"));
        assert!(explain(503, b"").contains("unavailable"));
        assert!(!explain(500, b"code 123456").contains("123456"));
    }
}
