use std::error::Error as _;
use std::time::Duration;

use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use rand::RngExt;

use crate::jobs::EmailImageAttachment;

const CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtpOptions {
    pub host: String,
    pub port: u16,
    pub secure: bool,
    pub username: String,
    pub password: String,
    pub ignore_cert: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendEmailOptions {
    pub from: String,
    pub to: String,
    pub subject: String,
    pub html: String,
    pub text: String,
    pub image_attachments: Vec<EmailImageAttachment>,
    pub smtp: SmtpOptions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendEmailResponse {
    pub message_id: String,
    pub response: String,
}

fn transport(options: &SmtpOptions) -> Result<AsyncSmtpTransport<Tokio1Executor>, String> {
    let parameters = TlsParameters::builder(options.host.clone())
        .dangerous_accept_invalid_certs(options.ignore_cert)
        .dangerous_accept_invalid_hostnames(options.ignore_cert)
        .build()
        .map_err(|error| describe(&error, options))?;
    let tls = if options.secure {
        Tls::Wrapper(parameters)
    } else {
        Tls::Opportunistic(parameters)
    };
    let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(options.host.clone())
        .port(options.port)
        .tls(tls)
        .timeout(Some(CONNECTION_TIMEOUT));
    if !options.username.is_empty() || !options.password.is_empty() {
        builder = builder.credentials(Credentials::new(
            options.username.clone(),
            options.password.clone(),
        ));
    }
    Ok(builder.build())
}

fn io_code(kind: std::io::ErrorKind) -> Option<&'static str> {
    use std::io::ErrorKind;
    Some(match kind {
        ErrorKind::ConnectionRefused => "ECONNREFUSED",
        ErrorKind::ConnectionReset => "ECONNRESET",
        ErrorKind::TimedOut => "ETIMEDOUT",
        ErrorKind::HostUnreachable => "EHOSTUNREACH",
        ErrorKind::NetworkUnreachable => "ENETUNREACH",
        _ => return None,
    })
}

fn describe(error: &lettre::transport::smtp::Error, options: &SmtpOptions) -> String {
    if error.is_timeout() {
        return "Connection timeout".to_owned();
    }
    if let Some(code) = error.status() {
        let message = error.to_string();
        let detail = message
            .split_once(": ")
            .map_or(message.as_str(), |(_, detail)| detail);
        let code = u16::from(code);
        if code == 535 || code == 534 {
            return format!("Invalid login: {code} {detail}");
        }
        return format!("{code} {detail}");
    }
    let mut source = error.source();
    while let Some(inner) = source {
        if let Some(io) = inner.downcast_ref::<std::io::Error>() {
            if let Some(code) = io_code(io.kind()) {
                return format!("connect {code} {}:{}", options.host, options.port);
            }
            if io.to_string().contains("failed to lookup address")
                || io.to_string().contains("nodename nor servname")
            {
                return format!("getaddrinfo ENOTFOUND {}", options.host);
            }
        }
        source = inner.source();
    }
    error.to_string()
}

pub async fn verify(options: &SmtpOptions) -> Result<(), String> {
    let transport = transport(options)?;
    match transport.test_connection().await {
        Ok(_) => Ok(()),
        Err(error) => Err(describe(&error, options)),
    }
}

fn random_hex(bytes: usize) -> String {
    let mut rng = rand::rng();
    (0..bytes)
        .map(|_| format!("{:02x}", rng.random::<u8>()))
        .collect()
}

fn message_id(from: &Mailbox) -> String {
    let id = [2, 2, 2, 6].iter().fold(random_hex(4), |id, len| {
        format!("{id}-{}", random_hex(*len))
    });
    format!("<{id}@{}>", from.email.domain())
}

fn content_type_for(filename: &str) -> ContentType {
    let mime = match immich_core::mime_types::get_filename_extension(filename)
        .to_lowercase()
        .as_str()
    {
        ".jpg" | ".jpeg" => "image/jpeg",
        ".webp" => "image/webp",
        ".png" => "image/png",
        ".avif" => "image/avif",
        ".gif" => "image/gif",
        _ => "application/octet-stream",
    };
    ContentType::parse(&format!("{mime}; name={filename}"))
        .or_else(|_| ContentType::parse(mime))
        .unwrap_or(ContentType::TEXT_PLAIN)
}

async fn build(options: &SendEmailOptions) -> Result<(Message, String), String> {
    let from: Mailbox = options.from.parse().map_err(|error| format!("{error}"))?;
    let to: Mailbox = options.to.parse().map_err(|error| format!("{error}"))?;
    let message_id = message_id(&from);
    let builder = Message::builder()
        .from(from)
        .to(to)
        .subject(options.subject.clone())
        .message_id(Some(message_id.clone()))
        .date_now();
    let message = if options.image_attachments.is_empty() {
        builder.multipart(MultiPart::alternative_plain_html(
            options.text.clone(),
            options.html.clone(),
        ))
    } else {
        let mut related = MultiPart::related().singlepart(SinglePart::html(options.html.clone()));
        for attachment in &options.image_attachments {
            let bytes = tokio::fs::read(&attachment.path)
                .await
                .map_err(|error| format!("{error}"))?;
            let part: SinglePart = Attachment::new_inline_with_name(
                attachment.cid.clone(),
                attachment.filename.clone(),
            )
            .body(bytes, content_type_for(&attachment.filename));
            related = related.singlepart(part);
        }
        builder.multipart(
            MultiPart::alternative()
                .singlepart(SinglePart::plain(options.text.clone()))
                .multipart(related),
        )
    };
    let message = message.map_err(|error| format!("{error}"))?;
    Ok((message, message_id))
}

pub async fn send(options: &SendEmailOptions) -> Result<SendEmailResponse, String> {
    let (message, message_id) = build(options).await?;
    let transport = transport(&options.smtp)?;
    let response = transport
        .send(message)
        .await
        .map_err(|error| describe(&error, &options.smtp))?;
    let response = format!(
        "{} {}",
        u16::from(response.code()),
        response.message().collect::<Vec<_>>().join(" ")
    );
    Ok(SendEmailResponse {
        message_id,
        response,
    })
}
