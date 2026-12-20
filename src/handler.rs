use crate::config::Config;
use axum::{
    body::{Body, to_bytes},
    extract::{State, rejection::LengthLimitError},
    http::StatusCode,
    response::IntoResponse,
};
use axum_extra::{TypedHeader, headers::ContentType};
use hickory_proto::{op::Message, serialize::binary::BinDecodable};
use std::{
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
};
use tokio::net::UdpSocket;

pub struct AppState {
    pub dns_ip: IpAddr,
    pub dns_port: u16,
}

impl AppState {
    pub fn new(config: &Config) -> Self {
        Self {
            dns_ip: config.dns_ip,
            dns_port: config.dns_port,
        }
    }
}

pub async fn handler(
    State(state): State<Arc<AppState>>,
    TypedHeader(content_type): TypedHeader<ContentType>,
    body: Body,
) -> Result<impl IntoResponse, StatusCode> {
    let application_dns_message: ContentType = "application/dns-message".parse().unwrap();

    if content_type != application_dns_message {
        return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    let body = to_bytes(body, 512).await.map_err(|err| {
        let source = std::error::Error::source(&err).unwrap();
        if source.is::<LengthLimitError>() {
            StatusCode::PAYLOAD_TOO_LARGE
        } else {
            StatusCode::BAD_REQUEST
        }
    })?;

    let msg = Message::from_bytes(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
    tracing::debug!("{}", msg);

    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    socket
        .connect((state.dns_ip, state.dns_port))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    socket
        .send(&body)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut buf = [0; 512];
    let amt = socket
        .recv(&mut buf)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((TypedHeader(application_dns_message), buf[..amt].to_vec()))
}
