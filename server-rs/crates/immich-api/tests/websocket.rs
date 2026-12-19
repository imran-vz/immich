mod common;

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use immich_services::ClientEvent;
use serde_json::Value;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn open(address: std::net::SocketAddr, authorization: Option<&str>) -> Socket {
    let url = format!("ws://{address}/api/socket.io/?EIO=4&transport=websocket");
    let mut request = match url.into_client_request() {
        Ok(request) => request,
        Err(error) => panic!("request: {error}"),
    };
    if let Some(value) = authorization {
        match value.parse() {
            Ok(value) => {
                request.headers_mut().insert("authorization", value);
            }
            Err(error) => panic!("header: {error}"),
        }
    }
    match tokio_tungstenite::connect_async(request).await {
        Ok((socket, _)) => socket,
        Err(error) => panic!("connect: {error}"),
    }
}

async fn next_text(socket: &mut Socket) -> String {
    loop {
        let message = match tokio::time::timeout(Duration::from_secs(5), socket.next()).await {
            Ok(Some(Ok(message))) => message,
            Ok(Some(Err(error))) => panic!("socket error: {error}"),
            Ok(None) => panic!("socket closed"),
            Err(_) => panic!("timed out waiting for a websocket message"),
        };
        match message {
            Message::Text(text) => {
                let text = text.to_string();
                if text == "2" {
                    if let Err(error) = socket.send(Message::text("3")).await {
                        panic!("pong: {error}");
                    }
                    continue;
                }
                return text;
            }
            Message::Close(_) => return "close".to_owned(),
            _ => {}
        }
    }
}

async fn handshake(socket: &mut Socket) {
    let open = next_text(socket).await;
    assert!(open.starts_with("0{"), "engine.io open packet: {open}");
    if let Err(error) = socket.send(Message::text("40")).await {
        panic!("connect packet: {error}");
    }
    let connect = next_text(socket).await;
    assert!(
        connect.starts_with("40{\"sid\":"),
        "socket.io connect: {connect}"
    );
}

fn event(text: &str) -> Value {
    let payload = text
        .strip_prefix("42")
        .unwrap_or_else(|| panic!("not an event: {text}"));
    match serde_json::from_str(payload) {
        Ok(value) => value,
        Err(error) => panic!("event json {payload}: {error}"),
    }
}

#[tokio::test]
async fn authenticated_socket_receives_version_and_room_events() {
    let Some(scratch) = common::Scratch::create().await else {
        return;
    };
    let address = common::spawn_server(&scratch.ctx).await;
    let mut socket = open(address, Some(&format!("Bearer {}", scratch.token))).await;
    handshake(&mut socket).await;

    let version = event(&next_text(&mut socket).await);
    assert_eq!(version[0], "on_server_version");
    assert_eq!(version[1]["featureLevel"], 5);

    let asset = uuid::Uuid::new_v4();
    scratch.ctx.ws.client_send(
        [scratch.session_id.to_string()],
        ClientEvent::OnAssetTrash(vec![asset]),
    );
    let trash = event(&next_text(&mut socket).await);
    assert_eq!(
        trash,
        serde_json::json!(["on_asset_trash", [asset.to_string()]])
    );

    scratch.ctx.ws.client_send(
        [uuid::Uuid::new_v4().to_string()],
        ClientEvent::OnUserDelete(uuid::Uuid::new_v4()),
    );
    scratch.ctx.ws.client_send(
        [scratch.user_id.to_string()],
        ClientEvent::OnAssetStackUpdate(vec![asset, asset]),
    );
    let stack = event(&next_text(&mut socket).await);
    assert_eq!(
        stack,
        serde_json::json!([
            "on_asset_stack_update",
            asset.to_string(),
            asset.to_string()
        ])
    );

    scratch.ctx.ws.client_broadcast(ClientEvent::OnConfigUpdate);
    let config = event(&next_text(&mut socket).await);
    assert_eq!(config, serde_json::json!(["on_config_update"]));

    drop(socket);
    scratch.drop_database().await;
}

#[tokio::test]
async fn unauthenticated_socket_gets_error_and_disconnect() {
    let Some(scratch) = common::Scratch::create().await else {
        return;
    };
    let address = common::spawn_server(&scratch.ctx).await;
    let mut socket = open(address, None).await;
    handshake(&mut socket).await;
    let error = event(&next_text(&mut socket).await);
    assert_eq!(error, serde_json::json!(["error", "unauthorized"]));
    let disconnect = next_text(&mut socket).await;
    assert_eq!(disconnect, "41");

    let mut socket = open(address, Some("Bearer not-a-token")).await;
    handshake(&mut socket).await;
    let error = event(&next_text(&mut socket).await);
    assert_eq!(error, serde_json::json!(["error", "unauthorized"]));

    scratch.drop_database().await;
}

#[tokio::test]
async fn unauthenticated_socket_is_held_while_gate_is_closed() {
    let Some(scratch) = common::Scratch::create().await else {
        return;
    };
    let address = common::spawn_server(&scratch.ctx).await;
    let mut socket = open(address, None).await;
    let hello = next_text(&mut socket).await;
    assert!(hello.starts_with("0{"), "engine.io open packet: {hello}");
    scratch.ctx.socket_gate.close();
    if let Err(error) = socket.send(Message::text("40")).await {
        panic!("connect packet: {error}");
    }
    let connect = next_text(&mut socket).await;
    assert!(
        connect.starts_with("40{\"sid\":"),
        "socket.io connect: {connect}"
    );
    let quiet = tokio::time::timeout(Duration::from_millis(500), next_text(&mut socket)).await;
    assert!(quiet.is_err(), "unexpected packet: {quiet:?}");

    scratch.ctx.socket_gate.reopen();
    let error = event(&next_text(&mut socket).await);
    assert_eq!(error, serde_json::json!(["error", "unauthorized"]));
    assert_eq!(next_text(&mut socket).await, "41");

    scratch.drop_database().await;
}

#[tokio::test]
async fn closing_server_refuses_new_sockets() {
    let ctx = common::lazy_ctx(&[]);
    let app = match immich_api::build(&ctx) {
        Ok(app) => app,
        Err(error) => panic!("build: {error}"),
    };
    let listener = match tokio::net::TcpListener::bind("127.0.0.1:0").await {
        Ok(listener) => listener,
        Err(error) => panic!("bind: {error}"),
    };
    let address = match listener.local_addr() {
        Ok(address) => address,
        Err(error) => panic!("address: {error}"),
    };
    app.closer().close().await;
    tokio::spawn(async move { immich_api::serve(listener, &app, std::future::pending()).await });

    let url = format!("ws://{address}/api/socket.io/?EIO=4&transport=websocket");
    match tokio_tungstenite::connect_async(url).await {
        Err(tokio_tungstenite::tungstenite::Error::Http(response)) => {
            assert_eq!(response.status().as_u16(), 503);
        }
        other => panic!("expected a refused handshake: {other:?}"),
    }
}

#[tokio::test]
async fn closing_server_drops_sockets_without_a_namespace() {
    let ctx = common::lazy_ctx(&[]);
    let app = match immich_api::build(&ctx) {
        Ok(app) => app,
        Err(error) => panic!("build: {error}"),
    };
    let closer = app.closer();
    let listener = match tokio::net::TcpListener::bind("127.0.0.1:0").await {
        Ok(listener) => listener,
        Err(error) => panic!("bind: {error}"),
    };
    let address = match listener.local_addr() {
        Ok(address) => address,
        Err(error) => panic!("address: {error}"),
    };
    tokio::spawn(async move { immich_api::serve(listener, &app, std::future::pending()).await });

    let mut socket = open(address, None).await;
    let hello = next_text(&mut socket).await;
    assert!(hello.starts_with("0{"), "engine.io open packet: {hello}");
    closer.close().await;
    if let Err(error) = socket.send(Message::text("40")).await {
        eprintln!("socket already closed: {error}");
    }
    loop {
        match tokio::time::timeout(Duration::from_secs(2), socket.next()).await {
            Ok(Some(Ok(Message::Text(text)))) => assert_eq!(text.as_str(), "2"),
            Ok(Some(Ok(_))) => {}
            Ok(Some(Err(_)) | None) => break,
            Err(_) => panic!("socket was left open"),
        }
    }
}
