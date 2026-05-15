use std::net::{IpAddr, SocketAddr};

use axum::http::HeaderMap;
use serde::Serialize;

const CF_CONNECTING_IP: &str = "cf-connecting-ip";
const X_REAL_IP: &str = "x-real-ip";
const X_FORWARDED_FOR: &str = "x-forwarded-for";
const USER_AGENT: &str = "user-agent";
const ACCEPT_LANGUAGE: &str = "accept-language";
const ACCEPT_ENCODING: &str = "accept-encoding";
const ACCEPT: &str = "accept";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
/// IP 来源枚举, 用来让 `/json` 调试输出能解释最终 IP 为什么被选中。
pub enum IpSource {
    CfConnectingIp,
    TcpPeer,
    XRealIp,
    XForwardedFor,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
/// 解析结果, 保留关键输入是为了排查 Cloudflared 和本地 TCP peer 的链路差异。
pub struct RealIp {
    pub ip: IpAddr,
    pub source: IpSource,
    pub tcp_peer: Option<IpAddr>,
    pub cf_connecting_ip: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
/// 请求快照, 用来支撑 `/all.json` 和浏览器首页展示, 只暴露排障需要的 header。
pub struct RequestSnapshot {
    pub ip: IpAddr,
    pub source: IpSource,
    pub tcp_peer: Option<IpAddr>,
    pub cf_connecting_ip: Option<String>,
    pub user_agent: Option<String>,
    pub language: Option<String>,
    pub encoding: Option<String>,
    pub mime: Option<String>,
    pub forwarded: Option<String>,
}

/// 按代理可信度解析访问者 IP, 优先使用 Cloudflare 明确传递的真实客户端地址。
pub fn resolve_real_ip(headers: &HeaderMap, tcp_peer: Option<SocketAddr>) -> Option<RealIp> {
    let peer_ip = tcp_peer.map(|addr| addr.ip());
    let cf_raw = header_value(headers, CF_CONNECTING_IP).map(ToOwned::to_owned);

    if let Some(ip) = parse_header_ip(headers, CF_CONNECTING_IP) {
        return Some(RealIp {
            ip,
            source: IpSource::CfConnectingIp,
            tcp_peer: peer_ip,
            cf_connecting_ip: cf_raw,
        });
    }

    if let Some(ip) = peer_ip {
        return Some(RealIp {
            ip,
            source: IpSource::TcpPeer,
            tcp_peer: peer_ip,
            cf_connecting_ip: cf_raw,
        });
    }

    if let Some(ip) = parse_header_ip(headers, X_REAL_IP) {
        return Some(RealIp {
            ip,
            source: IpSource::XRealIp,
            tcp_peer: None,
            cf_connecting_ip: cf_raw,
        });
    }

    first_forwarded_ip(headers).map(|ip| RealIp {
        ip,
        source: IpSource::XForwardedFor,
        tcp_peer: None,
        cf_connecting_ip: cf_raw,
    })
}

/// 生成 ifconfig.me 风格的请求信息快照, 避免每个 handler 重复解析 header。
pub fn request_snapshot(
    headers: &HeaderMap,
    tcp_peer: Option<SocketAddr>,
) -> Option<RequestSnapshot> {
    let real_ip = resolve_real_ip(headers, tcp_peer)?;

    Some(RequestSnapshot {
        ip: real_ip.ip,
        source: real_ip.source,
        tcp_peer: real_ip.tcp_peer,
        cf_connecting_ip: real_ip.cf_connecting_ip,
        user_agent: owned_header(headers, USER_AGENT),
        language: owned_header(headers, ACCEPT_LANGUAGE),
        encoding: owned_header(headers, ACCEPT_ENCODING),
        mime: owned_header(headers, ACCEPT),
        forwarded: owned_header(headers, X_FORWARDED_FOR),
    })
}

/// 判断首页是否应该返回 HTML, 只对明确接受 `text/html` 的浏览器请求启用。
pub fn wants_html(headers: &HeaderMap) -> bool {
    header_value(headers, ACCEPT)
        .map(|value| {
            value
                .split(',')
                .any(|item| item.trim().starts_with("text/html"))
        })
        .unwrap_or(false)
}

fn first_forwarded_ip(headers: &HeaderMap) -> Option<IpAddr> {
    let raw = header_value(headers, X_FORWARDED_FOR)?;
    let value = raw.split(',').next()?.trim();

    parse_ip(value)
}

fn parse_header_ip(headers: &HeaderMap, name: &str) -> Option<IpAddr> {
    let value = header_value(headers, name)?;

    parse_ip(value.trim())
}

fn header_value<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

fn owned_header(headers: &HeaderMap, name: &str) -> Option<String> {
    header_value(headers, name).map(ToOwned::to_owned)
}

fn parse_ip(value: &str) -> Option<IpAddr> {
    value.parse().ok()
}
