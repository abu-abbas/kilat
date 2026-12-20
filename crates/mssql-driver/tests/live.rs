//! Runs against a real SQL Server. Skipped unless `KILAT_TEST_MSSQL` names
//! one: `host:port/database;user;password` (the certificate is trusted, as
//! a development server's is self-signed). CI has no server, so these run
//! on a developer machine.

use mssql_driver::MssqlClient;
use ora_core::model::ConnectionAccess;
use ora_core::{ConnectionProfile, DbClient, DbKind, FetchLimits};

fn connect() -> Option<MssqlClient> {
    let spec = std::env::var("KILAT_TEST_MSSQL").ok()?;
    let mut parts = spec.split(';');
    let target = parts.next()?.to_string();
    let user = parts.next()?.to_string();
    let password = parts.next()?.to_string();
    let mut client = MssqlClient::new();
    client
        .connect(
            &ConnectionProfile {
                kind: DbKind::Mssql,
                username: user,
                connect_string: target,
                access: ConnectionAccess {
                    trust_server_certificate: true,
                    ..Default::default()
                },
                ..Default::default()
            },
            &password,
        )
        .expect("connect");
    Some(client)
}

fn scalar(db: &mut MssqlClient, sql: &str) -> String {
    db.query(sql, FetchLimits::grid()).unwrap().rows[0][0].display()
}

/// `COMMIT` typed in the editor ends the transaction: the next write must
/// open a new one, so Rollback still undoes it.
#[test]
fn commit_typed_in_the_editor_keeps_later_writes_pending() {
    let Some(mut db) = connect() else {
        eprintln!("KILAT_TEST_MSSQL not set: skipped");
        return;
    };
    let Some(mut other) = connect() else { return };
    db.execute("DROP TABLE IF EXISTS dbo.kt_tx").unwrap();
    db.execute("CREATE TABLE dbo.kt_tx (id INT PRIMARY KEY)")
        .unwrap();
    db.commit().unwrap();
    for end in ["COMMIT", "COMMIT TRANSACTION", "ROLLBACK"] {
        db.execute("DELETE FROM dbo.kt_tx").unwrap();
        db.commit().unwrap();
        db.execute("INSERT INTO dbo.kt_tx VALUES (1)").unwrap();
        db.execute(end).unwrap();
        db.execute("INSERT INTO dbo.kt_tx VALUES (2)").unwrap();
        db.rollback().unwrap();
        let expect = if end == "ROLLBACK" { "0" } else { "1" };
        let seen = scalar(
            &mut other,
            "SELECT COUNT(*) FROM dbo.kt_tx WITH (READCOMMITTEDLOCK)",
        );
        assert_eq!(seen, expect, "after {end}");
    }
    // A nested BEGIN TRANSACTION typed in the editor: Commit ends it all.
    db.execute("BEGIN TRANSACTION").unwrap();
    db.execute("INSERT INTO dbo.kt_tx VALUES (3)").unwrap();
    db.commit().unwrap();
    assert_eq!(scalar(&mut db, "SELECT @@TRANCOUNT"), "0");
    db.execute("DROP TABLE dbo.kt_tx").unwrap();
    db.commit().unwrap();
}

/// A data tab's new row goes to the database the tab was opened in, not
/// to the session's current one.
#[test]
fn grid_insert_goes_to_the_database_of_the_tab() {
    let Some(mut db) = connect() else {
        eprintln!("KILAT_TEST_MSSQL not set: skipped");
        return;
    };
    let current = scalar(&mut db, "SELECT DB_NAME()");
    assert_ne!(current, "tempdb");
    db.execute("DROP TABLE IF EXISTS tempdb.dbo.kt_ins")
        .unwrap();
    db.execute("CREATE TABLE tempdb.dbo.kt_ins (id INT)")
        .unwrap();
    db.commit().unwrap();
    db.insert_grid_row_in(
        Some("tempdb"),
        "dbo",
        "kt_ins",
        &[("id".to_string(), "7".to_string())],
    )
    .unwrap();
    db.commit().unwrap();
    assert_eq!(
        scalar(&mut db, "SELECT COUNT(*) FROM tempdb.dbo.kt_ins"),
        "1"
    );
    db.execute("DROP TABLE tempdb.dbo.kt_ins").unwrap();
    db.commit().unwrap();
}
