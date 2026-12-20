//! TLS for the MySQL connection.
//!
//! - A server on this machine (loopback) keeps the relaxed setting of a
//!   development server: TLS when it offers it, any certificate, plain text
//!   otherwise.
//! - Any other server must offer TLS and present a certificate that the
//!   operating system trusts for its host name, as SQL Server does.
//!   "Trust server certificate" skips the check (a self-signed server you
//!   know); "Allow unencrypted connection" accepts a server without TLS.
//!   Without them a server that cannot be checked is refused, so the
//!   password never goes to a machine in the middle.

use mysql::SslOpts;

pub(crate) fn options(verify: bool) -> SslOpts {
    if verify {
        SslOpts::default()
    } else {
        SslOpts::default()
            .with_danger_accept_invalid_certs(true)
            .with_danger_skip_domain_validation(true)
    }
}

/// A failure that means "this server does not do TLS" and so is worth a
/// second try without it.
pub(crate) fn is_tls_unavailable(err: &mysql::Error) -> bool {
    matches!(
        err,
        mysql::Error::DriverError(mysql::DriverError::TlsNotSupported)
    )
}
