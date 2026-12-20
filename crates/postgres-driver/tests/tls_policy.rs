//! TLS policy against real servers. Skipped unless `KILAT_TEST_POSTGRES_TLS`
//! is `plain_host:port/db;tls_host:port/db;user;password`, where the first
//! server has no TLS and the second a self-signed certificate, both reached
//! by an address that is not this machine (loopback is exempt).

use ora_core::model::ConnectionAccess;
use ora_core::{ConnectionProfile, DbClient, DbKind};
use postgres_driver::PostgresClient;

fn try_connect(target: &str, user: &str, pw: &str, access: ConnectionAccess) -> Result<(), String> {
    let mut client = PostgresClient::new();
    client
        .connect(
            &ConnectionProfile {
                kind: DbKind::Postgres,
                username: user.into(),
                connect_string: target.into(),
                access,
                ..Default::default()
            },
            pw,
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn remote_servers_need_checked_tls_unless_the_profile_relaxes_it() {
    let Ok(spec) = std::env::var("KILAT_TEST_POSTGRES_TLS") else {
        eprintln!("KILAT_TEST_POSTGRES_TLS not set: skipped");
        return;
    };
    let p: Vec<&str> = spec.split(';').collect();
    let (plain, tls, user, pw) = (p[0], p[1], p[2], p[3]);
    let strict = ConnectionAccess::default();
    let err = try_connect(plain, user, pw, strict).unwrap_err();
    assert!(err.contains("Allow unencrypted connection"), "{err}");
    let err = try_connect(tls, user, pw, strict).unwrap_err();
    assert!(err.contains("Trust server certificate"), "{err}");
    let relaxed = ConnectionAccess {
        allow_unencrypted: true,
        ..Default::default()
    };
    try_connect(plain, user, pw, relaxed).unwrap();
    let trusted = ConnectionAccess {
        trust_server_certificate: true,
        ..Default::default()
    };
    try_connect(tls, user, pw, trusted).unwrap();
    // Trusting the certificate does not allow plain text.
    assert!(try_connect(plain, user, pw, trusted).is_err());
}
