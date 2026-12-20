//! Keeping secrets out of text that is shown, logged or copied into a bug
//! report: passwords inside URLs (`http://user:pass@proxy:8080`) and a
//! known secret that an error message happens to quote.

const MASK: &str = "***";

/// Replace the password of every `scheme://user:password@host` in `text`
/// with `***`. Text without credentials comes back unchanged.
pub fn mask_url_credentials(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("://") {
        let start = i + 3;
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        // The authority ends at whitespace, a quote or the first slash.
        let end = after
            .find(|c: char| c.is_whitespace() || matches!(c, '/' | '"' | '\'' | '<' | '>'))
            .unwrap_or(after.len());
        let authority = &after[..end];
        match authority.rfind('@') {
            Some(at) => {
                let userinfo = &authority[..at];
                match userinfo.find(':') {
                    Some(colon) => {
                        out.push_str(&userinfo[..=colon]);
                        out.push_str(MASK);
                    }
                    None => out.push_str(userinfo),
                }
                out.push_str(&authority[at..]);
            }
            None => out.push_str(authority),
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// Replace every occurrence of `secret` in `text` with `***`. An empty
/// secret changes nothing.
pub fn scrub_secret(text: &str, secret: &str) -> String {
    if secret.is_empty() {
        text.to_string()
    } else {
        text.replace(secret, MASK)
    }
}

/// Split a proxy URL into the URL without its password and the password.
/// `http://bob:pw@host:8080` gives (`http://bob@host:8080`, `pw`). A URL
/// without a password, or without credentials at all, is returned as is.
pub fn split_proxy_password(url: &str) -> (String, Option<String>) {
    let url = url.trim();
    let start = url.find("://").map_or(0, |i| i + 3);
    let after = &url[start..];
    let end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let authority = &after[..end];
    let Some(at) = authority.rfind('@') else {
        return (url.to_string(), None);
    };
    let userinfo = &authority[..at];
    let Some(colon) = userinfo.find(':') else {
        return (url.to_string(), None);
    };
    let password = &userinfo[colon + 1..];
    let clean = format!(
        "{}{}{}",
        &url[..start],
        &userinfo[..colon],
        &url[start + at..]
    );
    (clean, Some(password.to_string()).filter(|p| !p.is_empty()))
}

/// Put `password` back into a proxy URL that names a user. A URL without a
/// user, or one that already carries a password, is returned unchanged.
pub fn join_proxy_password(url: &str, password: &str) -> String {
    let url = url.trim();
    let start = url.find("://").map_or(0, |i| i + 3);
    let after = &url[start..];
    let end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let authority = &after[..end];
    match authority.rfind('@') {
        Some(at) if !authority[..at].contains(':') && !password.is_empty() => {
            format!("{}:{}{}", &url[..start + at], password, &url[start + at..])
        }
        _ => url.to_string(),
    }
}

/// Whether the URL names a user (so a saved password may belong to it).
pub fn proxy_has_user(url: &str) -> bool {
    let url = url.trim();
    let start = url.find("://").map_or(0, |i| i + 3);
    let after = &url[start..];
    let end = after.find(['/', '?', '#']).unwrap_or(after.len());
    after[..end].contains('@')
}

/// One piece of a SQL statement for [`mask_sql_passwords`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SqlPiece {
    /// A bare word or number.
    Word,
    /// `'...'` (a string).
    Text,
    /// `"..."` (a quoted identifier; Oracle takes a password this way).
    Quoted,
    /// Any other character.
    Symbol(char),
}

/// Split `sql` into pieces with their byte ranges, skipping white space
/// and comments.
fn sql_pieces(sql: &str) -> Vec<(SqlPiece, std::ops::Range<usize>)> {
    let bytes = sql.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        let start = i;
        if c.is_ascii_whitespace() {
            i += 1;
        } else if sql[i..].starts_with("--") {
            i = sql[i..].find('\n').map_or(bytes.len(), |n| i + n);
        } else if sql[i..].starts_with("/*") {
            i = sql[i + 2..]
                .find("*/")
                .map_or(bytes.len(), |n| i + 2 + n + 2);
        } else if c == b'\'' || c == b'"' {
            i += 1;
            while i < bytes.len() {
                if bytes[i] == c {
                    // A doubled quote is one quote inside the string.
                    if bytes.get(i + 1) == Some(&c) {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                if c == b'\'' && bytes[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            let kind = if c == b'\'' {
                SqlPiece::Text
            } else {
                SqlPiece::Quoted
            };
            out.push((kind, start..i.min(bytes.len())));
        } else if c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c == b'#' || c >= 0x80 {
            while i < bytes.len() {
                let b = bytes[i];
                if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$' | b'#') || b >= 0x80 {
                    i += 1;
                } else {
                    break;
                }
            }
            out.push((SqlPiece::Word, start..i));
        } else {
            let ch = sql[i..].chars().next().unwrap_or(' ');
            i += ch.len_utf8();
            out.push((SqlPiece::Symbol(ch), start..i));
        }
    }
    out
}

/// Replace the passwords in a statement with `***`, for the query
/// history: `IDENTIFIED BY x` (Oracle, MySQL), `REPLACE x` after it,
/// `PASSWORD 'x'` (PostgreSQL, SQL Server `PASSWORD = 'x'`, MySQL
/// `SET PASSWORD [FOR u] = 'x'`). Other statements come back unchanged.
pub fn mask_sql_passwords(sql: &str) -> String {
    let pieces = sql_pieces(sql);
    let word = |ix: usize, w: &str| {
        pieces
            .get(ix)
            .is_some_and(|(k, r)| *k == SqlPiece::Word && sql[r.clone()].eq_ignore_ascii_case(w))
    };
    let mut secrets: Vec<std::ops::Range<usize>> = Vec::new();
    let mut identified = false;
    let mut ix = 0;
    while ix < pieces.len() {
        if word(ix, "IDENTIFIED") {
            identified = true;
        } else if identified && (word(ix, "BY") || word(ix, "REPLACE")) {
            // The value after BY (and after REPLACE, the old one).
            if let Some((kind, range)) = pieces.get(ix + 1) {
                if !matches!(kind, SqlPiece::Symbol(_)) {
                    secrets.push(range.clone());
                    ix += 1;
                }
            }
        } else if word(ix, "PASSWORD") {
            // The first string after PASSWORD, after `FOR user` up to `=`.
            let mut j = ix + 1;
            if word(j, "FOR") {
                while j < pieces.len() && pieces[j].0 != SqlPiece::Symbol('=') {
                    j += 1;
                }
            }
            while matches!(pieces.get(j), Some((SqlPiece::Symbol('=' | '('), _))) {
                j += 1;
            }
            if let Some((SqlPiece::Text, range)) = pieces.get(j) {
                secrets.push(range.clone());
                ix = j;
            }
        } else if matches!(pieces[ix].0, SqlPiece::Symbol(';')) {
            identified = false;
        }
        ix += 1;
    }
    if secrets.is_empty() {
        return sql.to_string();
    }
    let mut out = String::with_capacity(sql.len());
    let mut last = 0;
    for range in secrets {
        out.push_str(&sql[last..range.start]);
        let value = &sql[range.clone()];
        out.push_str(match value.as_bytes().first() {
            Some(b'\'') => "'***'",
            Some(b'"') => "\"***\"",
            _ => MASK,
        });
        last = range.end;
    }
    out.push_str(&sql[last..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_in_statements_are_masked() {
        for (sql, masked) in [
            (
                "CREATE USER bob IDENTIFIED BY s3cret",
                "CREATE USER bob IDENTIFIED BY ***",
            ),
            (
                "alter user bob identified by \"N3w pw\" replace old1",
                "alter user bob identified by \"***\" replace ***",
            ),
            (
                "CREATE USER 'bob'@'%' IDENTIFIED WITH caching_sha2_password BY 'p''w'",
                "CREATE USER 'bob'@'%' IDENTIFIED WITH caching_sha2_password BY '***'",
            ),
            (
                "CREATE ROLE app LOGIN PASSWORD 'x'",
                "CREATE ROLE app LOGIN PASSWORD '***'",
            ),
            (
                "CREATE LOGIN app WITH PASSWORD = 'Str0ng!', CHECK_POLICY = OFF",
                "CREATE LOGIN app WITH PASSWORD = '***', CHECK_POLICY = OFF",
            ),
            (
                "SET PASSWORD FOR 'bob'@'%' = 'pw'",
                "SET PASSWORD FOR 'bob'@'%' = '***'",
            ),
            (
                "CREATE DATABASE LINK l CONNECT TO u IDENTIFIED BY pw USING 'db'",
                "CREATE DATABASE LINK l CONNECT TO u IDENTIFIED BY *** USING 'db'",
            ),
        ] {
            assert_eq!(mask_sql_passwords(sql), masked, "{sql}");
        }
        // Nothing to hide, or the words only inside a string or a comment.
        for sql in [
            "ALTER USER bob ACCOUNT LOCK PASSWORD EXPIRE",
            "SELECT 'identified by x' FROM dual",
            "SELECT 1 -- identified by x",
            "UPDATE t SET note = 'password ''x'''",
        ] {
            assert_eq!(mask_sql_passwords(sql), sql);
        }
    }

    #[test]
    fn masks_the_password_in_urls_but_keeps_the_rest() {
        assert_eq!(
            mask_url_credentials("Invalid proxy (http://bob:s3cret@proxy:8080): bad"),
            "Invalid proxy (http://bob:***@proxy:8080): bad"
        );
        assert_eq!(
            mask_url_credentials("GET https://u:p@a.example/x and http://plain:80/y"),
            "GET https://u:***@a.example/x and http://plain:80/y"
        );
        assert_eq!(
            mask_url_credentials("http://bob@proxy:8080"),
            "http://bob@proxy:8080"
        );
        assert_eq!(mask_url_credentials("no url here"), "no url here");
        // An '@' in the password: the last one separates the host.
        assert_eq!(
            mask_url_credentials("http://bob:p@ss@proxy:8080/"),
            "http://bob:***@proxy:8080/"
        );
    }

    #[test]
    fn scrub_removes_a_quoted_secret() {
        assert_eq!(
            scrub_secret("rejected hunter2 twice: hunter2", "hunter2"),
            "rejected *** twice: ***"
        );
        assert_eq!(scrub_secret("keep", ""), "keep");
    }

    #[test]
    fn proxy_password_splits_and_joins() {
        let (clean, pw) = split_proxy_password("http://bob:s3cret@proxy:8080");
        assert_eq!(clean, "http://bob@proxy:8080");
        assert_eq!(pw.as_deref(), Some("s3cret"));
        assert_eq!(
            join_proxy_password(&clean, "s3cret"),
            "http://bob:s3cret@proxy:8080"
        );
        assert_eq!(
            split_proxy_password("proxy:8080"),
            ("proxy:8080".to_string(), None)
        );
        assert_eq!(
            split_proxy_password("http://bob@proxy:8080"),
            ("http://bob@proxy:8080".to_string(), None)
        );
        let (clean, pw) = split_proxy_password("bob:pw@proxy:3128");
        assert_eq!(
            (clean.as_str(), pw.as_deref()),
            ("bob@proxy:3128", Some("pw"))
        );
        assert_eq!(
            join_proxy_password("http://proxy:8080", "pw"),
            "http://proxy:8080"
        );
        assert!(proxy_has_user("http://bob@proxy"));
        assert!(!proxy_has_user("http://proxy:8080/path@x"));
    }
}
