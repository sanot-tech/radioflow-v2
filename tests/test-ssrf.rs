//! 🧪 SSRF guard law tests: public/private IPs, blocked hosts, URL validation.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
use radioflow::cubes::law::cube_ssrf::{host_is_blocked, ip_is_public, validate_url};
use std::net::IpAddr;
fn ip(s: &str) -> bool {
    ip_is_public(s.parse::<IpAddr>().unwrap())
}
t!(public_8_8_8_8, {
    assert!(ip("8.8.8.8"));
});
t!(public_1_1_1_1, {
    assert!(ip("1.1.1.1"));
});
t!(public_93_184_216_34, {
    assert!(ip("93.184.216.34"));
});
t!(public_2606, {
    assert!(ip("2606:4700:4700::1111"));
});
t!(ipv4_loopback_127_0_0_1, {
    assert!(!ip("127.0.0.1"));
});
t!(ipv4_loopback_127_255, {
    assert!(!ip("127.255.255.254"));
});
t!(ipv4_private_10, {
    assert!(!ip("10.0.0.1"));
});
t!(ipv4_private_192_168, {
    assert!(!ip("192.168.1.1"));
});
t!(ipv4_private_172_16, {
    assert!(!ip("172.16.0.1"));
});
t!(ipv4_private_172_31, {
    assert!(!ip("172.31.255.255"));
});
t!(ipv4_public_172_32, {
    assert!(ip("172.32.0.1"));
});
t!(ipv4_linklocal_169_254, {
    assert!(!ip("169.254.169.254"));
});
t!(ipv4_unspecified, {
    assert!(!ip("0.0.0.0"));
});
t!(ipv4_broadcast, {
    assert!(!ip("255.255.255.255"));
});
t!(ipv4_multicast, {
    assert!(!ip("224.0.0.1"));
});
t!(ipv4_documentation, {
    assert!(!ip("192.0.2.1"));
});
t!(ipv4_shared_cgnat, {
    assert!(!ip("100.64.0.1"));
});
t!(ipv4_benchmark, {
    assert!(!ip("198.18.0.1"));
});
t!(ipv4_reserved_240, {
    assert!(!ip("240.0.0.1"));
});
t!(ipv6_loopback, {
    assert!(!ip("::1"));
});
t!(ipv6_unspecified, {
    assert!(!ip("::"));
});
t!(ipv6_multicast, {
    assert!(!ip("ff02::1"));
});
t!(ipv6_ula, {
    assert!(!ip("fc00::1"));
});
t!(ipv6_ula_fd, {
    assert!(!ip("fd12:3456::1"));
});
t!(ipv6_linklocal, {
    assert!(!ip("fe80::1"));
});
t!(ipv6_documentation, {
    assert!(!ip("2001:db8::1"));
});
t!(ipv6_mapped_v4_loopback, {
    assert!(!ip("::ffff:127.0.0.1"));
});
t!(host_localhost_blocked, {
    assert!(host_is_blocked("localhost"));
});
t!(host_localhost_case_blocked, {
    assert!(host_is_blocked("LOCALHOST"));
});
t!(host_sub_localhost_blocked, {
    assert!(host_is_blocked("a.localhost"));
});
t!(host_dot_local_blocked, {
    assert!(host_is_blocked("printer.local"));
});
t!(host_metadata_blocked, {
    assert!(host_is_blocked("metadata.google.internal"));
});
t!(host_metadata_short_blocked, {
    assert!(host_is_blocked("metadata"));
});
t!(host_trailing_dot_blocked, {
    assert!(host_is_blocked("localhost."));
});
t!(host_empty_blocked, {
    assert!(host_is_blocked(""));
});
t!(host_example_allowed, {
    assert!(!host_is_blocked("example.com"));
});
t!(host_radio_allowed, {
    assert!(!host_is_blocked("radio.example.org"));
});
t!(url_https_public_ok, {
    assert!(validate_url("https://example.com/stream").is_ok());
});
t!(url_http_public_ok, {
    assert!(validate_url("http://example.com/stream").is_ok());
});
t!(url_public_ip_ok, {
    assert!(validate_url("http://93.184.216.34/stream").is_ok());
});
t!(url_ipv6_public_ok, {
    assert!(validate_url("https://[2606:4700:4700::1111]/stream").is_ok());
});
t!(url_ftp_rejected, {
    assert!(validate_url("ftp://example.com/a").is_err());
});
t!(url_file_rejected, {
    assert!(validate_url("file:///etc/passwd").is_err());
});
t!(url_js_rejected, {
    assert!(validate_url("javascript:alert(1)").is_err());
});
t!(url_data_rejected, {
    assert!(validate_url("data:text/plain,hi").is_err());
});
t!(url_credentials_rejected, {
    assert!(validate_url("https://user:pass@example.com/a").is_err());
});
t!(url_user_only_rejected, {
    assert!(validate_url("https://user@example.com/a").is_err());
});
t!(url_localhost_rejected, {
    assert!(validate_url("http://localhost/a").is_err());
});
t!(url_loopback_rejected, {
    assert!(validate_url("http://127.0.0.1/a").is_err());
});
t!(url_private_10_rejected, {
    assert!(validate_url("http://10.0.0.1/a").is_err());
});
t!(url_private_192_rejected, {
    assert!(validate_url("http://192.168.1.2/a").is_err());
});
t!(url_metadata_rejected, {
    assert!(validate_url("http://169.254.169.254/latest/meta-data").is_err());
});
t!(url_ipv6_loopback_rejected, {
    assert!(validate_url("http://[::1]/a").is_err());
});
t!(url_bad_syntax_rejected, {
    assert!(validate_url("not a url").is_err());
});
t!(url_empty_rejected, {
    assert!(validate_url("").is_err());
});
t!(url_relative_rejected, {
    assert!(validate_url("/stream").is_err());
});
t!(url_dot_local_rejected, {
    assert!(validate_url("http://box.local/a").is_err());
});
t!(url_trims_whitespace, {
    assert_eq!(validate_url("  https://example.com/a  ").unwrap().as_str(), "https://example.com/a");
});
#[tokio::test]
async fn async_validate_blocks_localhost() {
    assert!(radioflow::cubes::law::cube_ssrf::validate_public_url("http://localhost/a").await.is_err());
}
#[tokio::test]
async fn async_validate_blocks_literal_private() {
    assert!(radioflow::cubes::law::cube_ssrf::validate_public_url("http://10.1.2.3/a").await.is_err());
}
