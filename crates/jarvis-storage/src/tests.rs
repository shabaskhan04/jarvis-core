use super::*;
use std::{env, fs, process::Command, time::Duration};

fn memory() -> Store {
    Store::open(":memory:").unwrap()
}
fn count(s: &Store, sql: &str) -> i64 {
    s.0.query_row(sql, [], |r| r.get(0)).unwrap()
}

#[test]
fn sequences() -> Result<()> {
    let mut s = memory();
    let mut x = 739u32;
    let mut history = Vec::new();
    for t in 1..501 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = format!("item{}", x % 5);
        if x % 13 == 1 {
            s.message(t, "api", "user", Message::Plain("I said MY   brother here"))?;
            s.forget_fact("my brother", "colour")?;
            history.clear();
            assert_eq!(count(&s, "select count(*) from messages"), 0);
        } else {
            s.fact("My Brother", "colour", &v, t, 0.9)?;
            if history.last() != Some(&v) {
                history.push(v);
            }
        }
        assert_eq!(s.history("brother", "color")?, history);
        assert_eq!(
            count(&s, "select count(*) from facts where superseded_by is null"),
            i64::from(!history.is_empty())
        );
        assert_eq!(
            count(
                &s,
                "select count(*) from facts where superseded_by is not null and superseded_by<=id"
            ),
            0
        );
    }
    assert!(count(&s, "select count(*) from oplog where op='del'") > 0);
    s.0.execute_batch("insert into facts_fts(facts_fts,rank) values('integrity-check',1)")?;
    Ok(())
}
#[test]
fn canary() -> Result<()> {
    let s = memory();
    let secret = Secret::new(b"JARVIS_CANARY_SECRET_7f3a91".to_vec());
    s.vault(" Front  Door ", &["Main Door"], &secret, 1)?;
    assert!(s.vault("front door", &[], &secret, 2).is_err());
    assert!(s.vault("main door", &[], &secret, 2).is_err());
    let got = s.lookup(" MAIN   door ")?.unwrap();
    assert!(got.expose() == secret.expose());
    assert!(s.lookup("main")?.is_none());
    s.message(1, "api", "user", Message::Sensitive)?;
    assert!(format!("{got:?} {got}") == "*** ***");
    assert!(!s
        .export()?
        .windows(secret.expose().len())
        .any(|w| w == secret.expose()));
    assert_eq!(count(&s, "select count(payload) from oplog"), 0);
    s.0.execute("update vault set value=x'00'", [])?;
    assert!(s.lookup("front door").is_err());
    Ok(())
}
#[test]
fn round_trip() -> Result<()> {
    let mut s = memory();
    s.message(1, "btn", "user", Message::Plain("A   NOTE here"))?;
    s.chunk("a note", 1)?;
    s.forget_chunk("a note")?;
    assert_eq!(
        count(
            &s,
            "select count(*) from chunks_tri where chunks_tri match 'note'"
        ),
        0
    );
    assert_eq!(count(&s, "select count(*) from messages"), 0);
    s.chunk("keep", 2)?;
    s.fact("user", "home", "a", 1, 1.)?;
    s.fact("user", "home", "b", 2, 1.)?;
    s.reminder("wake", 3)?;
    s.schedule("wake", "0 8 * * *", "UTC", 4)?;
    for _ in 0..2 {
        s.enqueue("i", "btn", "ok")?;
        s.job("i", "tts", "{}", 5)?;
    }
    assert_eq!(count(&s, "select count(*) from jobs"), 1);
    s.pack("sample", "title", "body", "note", "1")?;
    let bytes = s.export()?;
    s.purge()?;
    assert_eq!(count(&s, "select count(*) from facts"), 0);
    s.import(&bytes)?;
    assert!(bytes == s.export()?);
    Ok(())
}

#[test]
fn crash_recovery() -> Result<()> {
    if let Ok(path) = env::var("JARVIS_CRASH_CHILD") {
        let mut s = Store::open(&path)?;
        s.0.create_scalar_function("pause_write", 0, Flags::SQLITE_UTF8, move |_| {
            fs::write(format!("{path}.ready"), b"").unwrap();
            std::thread::sleep(Duration::from_secs(15));
            Ok(0)
        })?;
        s.0.execute_batch(
            "create temp trigger pause after update on facts begin select pause_write(); end",
        )?;
        return s.fact("user", "key", "new", 2, 1.);
    }
    let dir = env::temp_dir().join(format!("jarvis-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("db");
    let db = path.to_str().unwrap();
    let mut s = Store::open(db)?;
    s.fact("user", "key", "old", 1, 1.)?;
    s.snapshot(dir.join("backup").to_str().unwrap())?;
    assert!(Store::open(dir.join("backup").to_str().unwrap())?.export()? == s.export()?);
    drop(s);
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", "tests::crash_recovery"])
        .env("JARVIS_CRASH_CHILD", db)
        .spawn()
        .unwrap();
    for _ in 0..500 {
        if dir.join("db.ready").exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(dir.join("db.ready").exists());
    let s = Store::open(db)?;
    assert_eq!(s.history("user", "key")?, ["old"]);
    assert_eq!(count(&s, "select count(*) from oplog"), 1);
    assert_eq!(
        count(
            &s,
            "select count(*) from pragma_integrity_check where integrity_check!='ok'"
        ),
        0
    );
    drop(s);
    fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
fn forget_indexes_and_audit() -> Result<()> {
    let mut s = memory();
    s.vault("locker", &["Side  Gate"], &Secret::new(vec![1, 2, 3]), 1)?;
    s.message(1, "api", "user", Message::Plain("open SIDE gate"))?;
    s.message(2, "api", "user", Message::Plain("other"))?;
    s.forget_vault("side gate")?;
    assert!(s.lookup("locker")?.is_none());
    assert_eq!(
        count(
            &s,
            "select count(*) from vault_fts where vault_fts match 'locker'"
        ),
        0
    );
    assert_eq!(
        count(&s, "select count(*) from messages where text='other'"),
        1
    );
    assert_eq!(count(&s, "select count(*) from oplog where op='del'"), 2);
    assert!(s.forget_chunk(" ").is_ok());
    assert_eq!(count(&s, "select count(*) from messages"), 1);
    Ok(())
}

#[test]
fn malformed_archive_rolls_back() -> Result<()> {
    let mut s = memory();
    s.chunk("keep", 1)?;
    s.fact("user", "city", "A", 1, 0.7)?;
    let mut doc: serde_json::Value = serde_json::from_slice(&s.export()?).unwrap();
    doc["facts"][0][10] = 1.into();
    s.purge()?;
    let before = s.export()?;
    let ops = count(&s, "select count(*) from oplog");
    assert!(s.import(&serde_json::to_vec(&doc).unwrap()).is_err());
    assert!(s.export()? == before);
    assert_eq!(count(&s, "select count(*) from oplog"), ops);
    Ok(())
}

#[test]
fn migration_and_private_snapshot() -> Result<()> {
    let dir = env::temp_dir().join(format!("jarvis-copy-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("copy.db");
    let dest = path.to_str().unwrap();
    let mut db = memory();
    let schema = count(&db, "pragma schema_version");
    migrate(&mut db.0)?;
    assert_eq!(count(&db, "pragma user_version"), 2);
    assert_eq!(count(&db, "pragma schema_version"), schema);
    assert_eq!(count(&db, "pragma foreign_keys"), 1);
    assert_eq!(count(&db, "pragma cache_size"), -4096);
    let secret = Secret::new(vec![0, 255, 0, 18]);
    db.vault("entry", &["other"], &secret, 1)?;
    db.snapshot(dest)?;
    assert!(db.snapshot(dest).is_err());
    db.purge()?;
    assert!(db.lookup("entry")?.is_none());
    let copy = Store::open(dest)?;
    assert_eq!(
        count(
            &copy,
            "select count(*) from pragma_journal_mode where journal_mode='wal'"
        ),
        1
    );
    assert!(copy.lookup("other")?.unwrap().expose() == secret.expose());
    assert_eq!(
        fs::metadata(dest).unwrap().permissions().mode() & 0o777,
        0o600
    );
    drop(copy);
    fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
fn security_public_writes_and_restore() -> Result<()> {
    let source = Store::open(":memory:")?;
    let value = "private-needle";
    source.message(0, value, value, Message::Plain(value))?;
    source.chunk(value, 0)?;
    let archive = source.export()?;
    let mut db = Store::open(":memory:")?;
    let secret = Secret::new(value.as_bytes().to_vec());
    db.vault("locker", &[], &secret, 0)?;
    assert!(db
        .message(0, "local", "user", Message::Plain(value))
        .is_err());
    assert!(db.reminder(value, 1).is_err());
    assert!(db.job("id", "cloud_qa", value, 0).is_err());
    assert!(db.chunk(value, 0).is_err());
    assert!(db.import(&archive).is_err());
    assert!(db.vault("other", &[value], &secret, 0).is_err());
    source.vault("locker", &[], &secret, 0)?;
    assert!(count(&source, "select count(*) from messages where redacted=1") == 1);
    assert!(source.export().is_err());
    Ok(())
}

#[test]
fn security_sqlite_wal_memory_disclosure() {
    // RUSTSEC-2026-0459 affects SQLite versions before 3.54.0.
    assert!(rusqlite::version_number() >= 3_054_000);
}
