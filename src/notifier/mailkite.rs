// Vigil
//
// Microservices Status Page
// Copyright: 2018, Valerian Saliou <valerian@valeriansaliou.name>
// License: Mozilla Public License v2.0 (MPL v2.0)

use std::time::Duration;

use reqwest::blocking::Client;

use super::generic::{GenericNotifier, Notification, DISPATCH_TIMEOUT_SECONDS};
use crate::config::config::ConfigNotify;
use crate::APP_CONF;

const MAILKITE_API_URL: &str = "https://api.mailkite.dev/v1/send";
const MAILKITE_ERROR_BODY_MAX_CHARS: usize = 300;

lazy_static! {
    static ref MAILKITE_HTTP_CLIENT: Client = Client::builder()
        .timeout(Duration::from_secs(DISPATCH_TIMEOUT_SECONDS))
        .gzip(true)
        .build()
        .unwrap();
}

pub struct MailKiteNotifier;

#[derive(Serialize, Debug)]
pub struct MailKitePayload {
    pub from: String,
    pub to: String,
    pub subject: String,
    pub text: String,
    pub html: String,
}

impl GenericNotifier for MailKiteNotifier {
    fn attempt(notify: &ConfigNotify, notification: &Notification) -> Result<(), bool> {
        if let Some(ref mailkite) = notify.mailkite {
            let payload = build_payload(
                APP_CONF.branding.page_title.as_str(),
                APP_CONF.branding.page_url.as_str(),
                notification,
                mailkite.from.as_str(),
                mailkite.to.as_str(),
            );

            debug!(
                "will send MailKite notification with subject: {}",
                &payload.subject
            );

            // Deliver the message to the MailKite API
            if let Err(err) = deliver(
                &MAILKITE_HTTP_CLIENT,
                MAILKITE_API_URL,
                mailkite.api_key.as_str(),
                &payload,
            ) {
                error!("failed to send MailKite notification: {err}");

                return Err(true);
            }

            return Ok(());
        }

        Err(false)
    }

    fn can_notify(notify: &ConfigNotify, notification: &Notification) -> bool {
        if let Some(ref mailkite_config) = notify.mailkite {
            notification.expected(mailkite_config.reminders_only)
        } else {
            false
        }
    }

    fn name() -> &'static str {
        "mailkite"
    }
}

fn build_payload(
    page_title: &str,
    page_url: &str,
    notification: &Notification,
    from: &str,
    to: &str,
) -> MailKitePayload {
    let nodes_label = notification.replicas.join(", ");

    MailKitePayload {
        from: from.to_owned(),
        to: to.to_owned(),
        subject: build_subject(notification, &nodes_label),
        text: build_text(page_title, page_url, notification, &nodes_label),
        html: build_html(page_title, page_url, notification, &nodes_label),
    }
}

fn build_subject(notification: &Notification, nodes_label: &str) -> String {
    if nodes_label.is_empty() {
        notification.status.as_str().to_uppercase()
    } else {
        format!(
            "{} | {}",
            notification.status.as_str().to_uppercase(),
            nodes_label
        )
    }
}

fn build_text(
    page_title: &str,
    page_url: &str,
    notification: &Notification,
    nodes_label: &str,
) -> String {
    let mut message = String::new();

    if notification.startup == true {
        message.push_str(&format!("Status startup alert from: {}\n", page_title));
    } else if notification.changed == true {
        message.push_str(&format!("Status change report from: {}\n", page_title));
    } else {
        message.push_str(&format!("Status unchanged reminder from: {}\n", page_title));
    }

    message.push_str("\n--\n");
    message.push_str(&format!("Status: {:?}\n", notification.status));
    message.push_str(&format!("Nodes: {}\n", nodes_label));
    message.push_str(&format!("Time: {}\n", notification.time));
    message.push_str(&format!("URL: {}", page_url));

    message.push_str("\n--\n");
    message.push_str("\n");
    message.push_str("To unsubscribe, please edit your status page configuration.");

    message
}

fn build_html(
    page_title: &str,
    page_url: &str,
    notification: &Notification,
    nodes_label: &str,
) -> String {
    let heading = if notification.startup == true {
        format!("Status startup alert from: {}", html_escape(page_title))
    } else if notification.changed == true {
        format!("Status change report from: {}", html_escape(page_title))
    } else {
        format!(
            "Status unchanged reminder from: {}",
            html_escape(page_title)
        )
    };

    let escaped_url = html_escape(page_url);

    format!(
        "<!DOCTYPE html>\n<html>\n<body>\n<h2>{heading}</h2>\n\
         <p><strong>Status:</strong> {:?}</p>\n\
         <p><strong>Nodes:</strong> {}</p>\n\
         <p><strong>Time:</strong> {}</p>\n\
         <p><strong>URL:</strong> <a href=\"{url}\">{url}</a></p>\n\
         <hr>\n\
         <p>To unsubscribe, please edit your status page configuration.</p>\n\
         </body>\n</html>",
        notification.status,
        html_escape(nodes_label),
        html_escape(notification.time.as_str()),
        heading = heading,
        url = escaped_url,
    )
}

fn html_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());

    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }

    escaped
}

fn deliver(
    client: &Client,
    endpoint: &str,
    api_key: &str,
    payload: &MailKitePayload,
) -> Result<(), String> {
    let response = client
        .post(endpoint)
        .bearer_auth(api_key)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .json(payload)
        .send()
        .map_err(|err| format!("request failed: {err}"))?;

    let status = response.status();

    if status.is_success() {
        return Ok(());
    }

    let body = response.text().unwrap_or_default();
    let redacted = body.replace(api_key, "[redacted]");
    let snippet: String = redacted
        .trim()
        .chars()
        .take(MAILKITE_ERROR_BODY_MAX_CHARS)
        .collect();

    if snippet.is_empty() {
        Err(format!("MailKite API returned HTTP {status}"))
    } else {
        Err(format!("MailKite API returned HTTP {status}: {snippet}"))
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::config::config::ConfigNotifyMailKite;
    use crate::prober::status::Status;

    fn sample_notification(
        status: Status,
        replicas: Vec<&'static str>,
        changed: bool,
        startup: bool,
    ) -> Notification<'static> {
        let status: &'static Status = Box::leak(Box::new(status));

        Notification {
            status,
            time: "12:34:56 UTC+00:00".to_owned(),
            replicas,
            changed,
            escalated: None,
            startup,
        }
    }

    fn spawn_mock_server(
        status_line: &'static str,
        response_body: &'static str,
    ) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (sender, receiver) = mpsc::channel();

        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut buffer = [0_u8; 4096];

            loop {
                let read = match stream.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(read) => read,
                    Err(_) => break,
                };

                request.extend_from_slice(&buffer[..read]);

                let text = String::from_utf8_lossy(&request);
                if let Some(headers_end) = text.find("\r\n\r\n") {
                    let headers = &text[..headers_end];
                    let content_length = headers
                        .lines()
                        .find_map(|line| {
                            let lower = line.to_ascii_lowercase();
                            if lower.starts_with("content-length:") {
                                line.split(':')
                                    .nth(1)
                                    .and_then(|value| value.trim().parse::<usize>().ok())
                            } else {
                                None
                            }
                        })
                        .unwrap_or(0);

                    if request.len() >= headers_end + 4 + content_length {
                        break;
                    }
                }
            }

            sender
                .send(String::from_utf8_lossy(&request).to_string())
                .unwrap();

            let response = format!(
                "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                status_line,
                response_body.len(),
                response_body
            );
            stream.write_all(response.as_bytes()).unwrap();
            stream.flush().unwrap();
        });

        (format!("http://{}", address), receiver)
    }

    #[test]
    fn config_deserializes_with_defaults() {
        let config: ConfigNotifyMailKite = toml::from_str(
            r#"
            api_key = "mk_test_key"
            from = "Vigil <alerts@example.com>"
            to = "ops@example.com"
            "#,
        )
        .unwrap();

        assert_eq!(config.api_key, "mk_test_key");
        assert_eq!(config.from, "Vigil <alerts@example.com>");
        assert_eq!(config.to, "ops@example.com");
        assert_eq!(config.reminders_only, false);
    }

    #[test]
    fn config_deserializes_reminders_only() {
        let config: ConfigNotifyMailKite = toml::from_str(
            r#"
            api_key = "mk_test_key"
            from = "Vigil <alerts@example.com>"
            to = "ops@example.com"
            reminders_only = true
            "#,
        )
        .unwrap();

        assert_eq!(config.reminders_only, true);
    }

    #[test]
    fn config_requires_required_fields() {
        let missing_to = toml::from_str::<ConfigNotifyMailKite>(
            r#"
            api_key = "mk_test_key"
            from = "Vigil <alerts@example.com>"
            "#,
        );

        assert!(missing_to.is_err());
    }

    #[test]
    fn subject_includes_status_and_nodes() {
        let notification = sample_notification(Status::Dead, vec!["web:router:1"], true, false);

        assert_eq!(
            build_subject(&notification, "web:router:1"),
            "DEAD | web:router:1"
        );
        assert_eq!(build_subject(&notification, ""), "DEAD");
    }

    #[test]
    fn text_formats_startup_changed_and_reminder() {
        let startup = sample_notification(Status::Healthy, vec![], false, true);
        let startup_text = build_text("Crisp Status", "https://status.example.com/", &startup, "");
        assert!(startup_text.contains("Status startup alert from: Crisp Status"));
        assert!(startup_text.contains("Status: Healthy"));
        assert!(startup_text.contains("URL: https://status.example.com/"));
        assert!(
            startup_text.contains("To unsubscribe, please edit your status page configuration.")
        );

        let changed = sample_notification(Status::Dead, vec!["web:router:1"], true, false);
        let changed_text = build_text(
            "Crisp Status",
            "https://status.example.com/",
            &changed,
            "web:router:1",
        );
        assert!(changed_text.contains("Status change report from: Crisp Status"));
        assert!(changed_text.contains("Status: Dead"));
        assert!(changed_text.contains("Nodes: web:router:1"));

        let reminder = sample_notification(Status::Dead, vec!["web:router:1"], false, false);
        let reminder_text = build_text(
            "Crisp Status",
            "https://status.example.com/",
            &reminder,
            "web:router:1",
        );
        assert!(reminder_text.contains("Status unchanged reminder from: Crisp Status"));
    }

    #[test]
    fn html_escapes_dynamic_values() {
        let notification = sample_notification(Status::Sick, vec!["node<1>&2"], true, false);
        let html = build_html(
            "Status <script>alert(1)</script>",
            "https://status.example.com/?a=1&b=\"2\"",
            &notification,
            "node<1>&2",
        );

        assert!(html.contains("Status &lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("node&lt;1&gt;&amp;2"));
        assert!(html.contains("https://status.example.com/?a=1&amp;b=&quot;2&quot;"));
        assert!(html.contains("Status:</strong> Sick"));
        assert!(!html.contains("<script>"));
    }

    #[test]
    fn payload_contains_expected_fields() {
        let notification = sample_notification(Status::Partial, vec!["api:node:1"], true, false);
        let payload = build_payload(
            "Crisp Status",
            "https://status.example.com/",
            &notification,
            "Vigil <alerts@example.com>",
            "ops@example.com",
        );

        assert_eq!(payload.from, "Vigil <alerts@example.com>");
        assert_eq!(payload.to, "ops@example.com");
        assert_eq!(payload.subject, "PARTIAL | api:node:1");
        assert!(payload
            .text
            .contains("Status change report from: Crisp Status"));
        assert!(payload.html.contains("Crisp Status"));
    }

    #[test]
    fn deliver_sends_bearer_json_request_on_success() {
        let (endpoint, receiver) =
            spawn_mock_server("200 OK", r#"{"id":"msg_123","status":"queued"}"#);
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let notification = sample_notification(Status::Dead, vec!["web:router:1"], true, false);
        let payload = build_payload(
            "Crisp Status",
            "https://status.example.com/",
            &notification,
            "Vigil <alerts@example.com>",
            "ops@example.com",
        );

        let result = deliver(&client, &endpoint, "mk_test_key", &payload);
        assert!(result.is_ok());

        let request = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(request.starts_with("POST / HTTP/1.1"));
        assert!(request
            .to_ascii_lowercase()
            .contains("authorization: bearer mk_test_key"));
        assert!(request
            .to_ascii_lowercase()
            .contains("content-type: application/json"));
        assert!(request.contains(r#""from":"Vigil <alerts@example.com>""#));
        assert!(request.contains(r#""to":"ops@example.com""#));
        assert!(request.contains(r#""subject":"DEAD | web:router:1""#));
        assert!(request.contains(r#""text":"#));
        assert!(request.contains(r#""html":"#));
    }

    #[test]
    fn deliver_reports_non_2xx_without_leaking_api_key() {
        let (endpoint, receiver) = spawn_mock_server(
            "401 Unauthorized",
            r#"{"error":"invalid api key mk_secret_key"}"#,
        );
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let notification = sample_notification(Status::Dead, vec!["web:router:1"], true, false);
        let payload = build_payload(
            "Crisp Status",
            "https://status.example.com/",
            &notification,
            "Vigil <alerts@example.com>",
            "ops@example.com",
        );

        let result = deliver(&client, &endpoint, "mk_secret_key", &payload);
        let error = result.unwrap_err();

        assert!(error.contains("HTTP 401 Unauthorized"));
        assert!(error.contains("[redacted]"));
        assert!(!error.contains("mk_secret_key"));

        let request = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(request
            .to_ascii_lowercase()
            .contains("authorization: bearer mk_secret_key"));
    }

    #[test]
    fn deliver_reports_network_errors_without_leaking_api_key() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);

        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let notification = sample_notification(Status::Dead, vec!["web:router:1"], true, false);
        let payload = build_payload(
            "Crisp Status",
            "https://status.example.com/",
            &notification,
            "Vigil <alerts@example.com>",
            "ops@example.com",
        );

        let result = deliver(
            &client,
            &format!("http://{}", address),
            "mk_secret_key",
            &payload,
        );
        let error = result.unwrap_err();

        assert!(error.contains("request failed"));
        assert!(!error.contains("mk_secret_key"));
    }

    #[test]
    fn can_notify_respects_reminders_only() {
        let notify: ConfigNotify = toml::from_str(
            r#"
            reminder_interval = 60

            [mailkite]
            api_key = "mk_test_key"
            from = "Vigil <alerts@example.com>"
            to = "ops@example.com"
            reminders_only = true
            "#,
        )
        .unwrap();

        let changed = sample_notification(Status::Dead, vec!["web:router:1"], true, false);
        let reminder = sample_notification(Status::Dead, vec!["web:router:1"], false, false);

        assert!(!MailKiteNotifier::can_notify(&notify, &changed));
        assert!(MailKiteNotifier::can_notify(&notify, &reminder));
    }
}
