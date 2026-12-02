/*
* wss connection test
*
* - Server is verified against our own test CA ('test/ca.crt'; no public CA bundle).
* - Edge authenticates with the test device certificate + key ('test/dev.{crt,key}').
* - The PEM files are embedded at compile time; NUL is appended as required by ESP-IDF API.
*/
use embassy_time::{Duration, Instant, Timer};
use esp_idf_svc::{
    tls::X509,
    ws::{
        client::{ EspWebSocketClient, EspWebSocketClientConfig, EspWebSocketTransport, WebSocketEventType, },
        FrameType
    },
};

use log::{debug, error, info, warn};
use core::time::Duration as CoreDuration;

/// Include a crt|key file, appending a '\0' to it. Create a PEM out of that. :)
///
/// @note Needs 'main.rs' to have '#![feature(concat_bytes)]'.
macro_rules! include_pem {
    ($path:expr) => {{
        esp_idf_svc::tls::X509::pem_until_nul(
            concat_bytes!( include_bytes!($path), b"\0" )
        )
    }};
}

const CA_CERT: X509<'static> = include_pem!("../test/ca.crt");
const DEVICE_CERT: X509<'static> = include_pem!("../test/dev.crt");
const DEVICE_KEY: X509<'static> = include_pem!("../test/dev.key");

/// Connect, send one text message, and keep the client (returned) so the connection stays up.
pub async fn run(url: &str) -> EspWebSocketClient<'static> {
    let config = EspWebSocketClientConfig {
        transport: EspWebSocketTransport::TransportOverSSL,
        server_cert: Some(CA_CERT),         // trust anchor: our CA only
        client_cert: Some(DEVICE_CERT),
        client_key: Some(DEVICE_KEY),
        task_stack: 8192,                   // TLS handshake runs in the client's task
        ..Default::default()
    };

    info!("wss: connecting to {url}");
    let mut client = match EspWebSocketClient::new(url, &config, CoreDuration::from_secs(10), |ev| {
        match ev {
            Ok(ev) => match &ev.event_type {
                WebSocketEventType::Connected => info!("wss: connected"),
                WebSocketEventType::Disconnected => warn!("wss: disconnected"),
                WebSocketEventType::Text(msg) => match msg.complete_str() {
                    Some(Ok(s)) => info!("wss: received: {s:?}"),
                    _ => info!("wss: received a text chunk ({} bytes)", msg.data().len()),
                },
                WebSocketEventType::Close(reason) => info!("wss: closed by server: {reason:?}"),
                _ => {}
            },
            // 'esp_websocket_client' >= 1.x emits events that 'esp-idf-svc' 0.54 doesn't know
            // ('BEGIN', 'HEADER_RECEIVED', 'FINISH'); it reports them as 'ESP_ERR_INVALID_ARG'. Harmless.
            Err(e) if e.0.code() == esp_idf_svc::sys::ESP_ERR_INVALID_ARG => {
                debug!("wss: unknown event type (ignored)");
            }
            Err(e) => error!("wss: error: {e:?}"),
        }
    }) {
        Ok(c) => c,
        Err(e) => {
            panic!("wss: client creation failed: {e:?}");
        }
    };

    // Connecting happens in the client's own task; wait for it without blocking the executor.
    let t0 = Instant::now();
    while !client.is_connected() {
        if t0.elapsed() > Duration::from_secs(15) {
            error!("wss: not connected after 15s (see the TLS errors above)");
            return client;    // keeps retrying in the background
        }
        Timer::after(Duration::from_millis(100)).await;
    }

    let msg = "hello from Edge";
    match client.send(FrameType::Text(false), msg.as_bytes()) {
        Ok(()) => info!("wss: sent: {msg:?}"),
        Err(e) => error!("wss: send failed: {e:?}"),
    }

    client
}
