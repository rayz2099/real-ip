use std::net::{IpAddr, SocketAddr};

use axum::http::{HeaderMap, HeaderName};
use real_ip::{request_snapshot, resolve_real_ip, wants_html, IpSource};

fn headers(items: &[(&str, &str)]) -> HeaderMap {
    let mut headers = HeaderMap::new();

    for (name, value) in items {
        let name = HeaderName::from_bytes(name.as_bytes()).expect("valid header name");
        headers.insert(name, value.parse().expect("valid header value"));
    }

    headers
}

fn peer(value: &str) -> SocketAddr {
    value.parse().expect("valid socket addr")
}

#[test]
fn cf_connecting_ip_has_highest_priority() {
    let headers = headers(&[
        ("CF-Connecting-IP", "203.0.113.10"),
        ("X-Real-IP", "198.51.100.20"),
        ("X-Forwarded-For", "198.51.100.30"),
    ]);

    let real_ip = resolve_real_ip(&headers, Some(peer("127.0.0.1:9000"))).expect("real ip");

    assert_eq!(real_ip.ip, IpAddr::from([203, 0, 113, 10]));
    assert_eq!(real_ip.source, IpSource::CfConnectingIp);
}

#[test]
fn invalid_cf_header_uses_tcp_peer() {
    let headers = headers(&[("CF-Connecting-IP", "not-an-ip")]);

    let real_ip = resolve_real_ip(&headers, Some(peer("127.0.0.1:9000"))).expect("real ip");

    assert_eq!(real_ip.ip, IpAddr::from([127, 0, 0, 1]));
    assert_eq!(real_ip.source, IpSource::TcpPeer);
}

#[test]
fn tcp_peer_has_priority_over_generic_http_headers() {
    let headers = headers(&[
        ("X-Real-IP", "198.51.100.20"),
        ("X-Forwarded-For", "198.51.100.30"),
    ]);

    let real_ip = resolve_real_ip(&headers, Some(peer("10.0.0.5:9000"))).expect("real ip");

    assert_eq!(real_ip.ip, IpAddr::from([10, 0, 0, 5]));
    assert_eq!(real_ip.source, IpSource::TcpPeer);
}

#[test]
fn x_real_ip_is_used_when_no_tcp_peer_exists() {
    let headers = headers(&[("X-Real-IP", "198.51.100.20")]);

    let real_ip = resolve_real_ip(&headers, None).expect("real ip");

    assert_eq!(real_ip.ip, IpAddr::from([198, 51, 100, 20]));
    assert_eq!(real_ip.source, IpSource::XRealIp);
}

#[test]
fn x_forwarded_for_uses_first_valid_ip_when_no_better_source_exists() {
    let headers = headers(&[("X-Forwarded-For", "2001:db8::1, 198.51.100.30")]);

    let real_ip = resolve_real_ip(&headers, None).expect("real ip");

    assert_eq!(real_ip.ip, "2001:db8::1".parse::<IpAddr>().expect("ipv6"));
    assert_eq!(real_ip.source, IpSource::XForwardedFor);
}

#[test]
fn html_is_selected_only_when_accept_header_prefers_html() {
    let browser_headers = headers(&[("Accept", "text/html,application/xhtml+xml")]);
    let curl_headers = headers(&[("Accept", "*/*")]);

    assert!(wants_html(&browser_headers));
    assert!(!wants_html(&curl_headers));
}

#[test]
fn request_snapshot_contains_ifconfig_like_header_details() {
    let headers = headers(&[
        ("CF-Connecting-IP", "203.0.113.10"),
        ("User-Agent", "curl/8.7.1"),
        ("Accept-Language", "zh-CN,zh;q=0.9"),
        ("Accept-Encoding", "gzip, br"),
        ("Accept", "*/*"),
        ("X-Forwarded-For", "198.51.100.30"),
    ]);

    let snapshot = request_snapshot(&headers, Some(peer("127.0.0.1:9000"))).expect("snapshot");

    assert_eq!(snapshot.ip, IpAddr::from([203, 0, 113, 10]));
    assert_eq!(snapshot.user_agent, Some("curl/8.7.1".to_owned()));
    assert_eq!(snapshot.language, Some("zh-CN,zh;q=0.9".to_owned()));
    assert_eq!(snapshot.encoding, Some("gzip, br".to_owned()));
    assert_eq!(snapshot.mime, Some("*/*".to_owned()));
    assert_eq!(snapshot.forwarded, Some("198.51.100.30".to_owned()));
}
