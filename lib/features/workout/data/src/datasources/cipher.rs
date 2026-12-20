use super::{Connection, ERROR, Path, Result};
pub fn open(path: &Path, key: &str) -> Result<Connection> {
    if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ERROR);
    }
    let db = Connection::open(path).map_err(|_| ERROR)?;
    db.execute_batch(&format!(
        "PRAGMA key=\"x'{key}'\";PRAGMA foreign_keys=ON;PRAGMA temp_store=MEMORY;"
    ))
    .map_err(|_| ERROR)?;
    let version: String = db
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .map_err(|_| ERROR)?;
    if version.is_empty() {
        return Err(ERROR);
    }
    db.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
        r.get::<_, i64>(0)
    })
    .map_err(|_| ERROR)?;
    Ok(db)
}
// Never replace a working database until the encrypted copy has been verified.
pub fn migrate(legacy: &Path, target: &Path, key: &str) -> Result<()> {
    if !legacy.exists() || target.exists() {
        return Ok(());
    }
    let tmp = target.with_extension(format!("{}.tmp", uuid::Uuid::now_v7()));
    let source = Connection::open(legacy).map_err(|_| ERROR)?;
    let version: i64 = source
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|_| ERROR)?;
    if version != 1 {
        return Err(ERROR);
    }
    let count: i64 = source
        .query_row("SELECT count(*) FROM sessions", [], |r| r.get(0))
        .map_err(|_| ERROR)?;
    source
        .execute(
            "ATTACH DATABASE ? AS encrypted KEY ?",
            rusqlite::params![tmp.to_str().ok_or(ERROR)?, format!("x'{key}'")],
        )
        .map_err(|_| ERROR)?;
    source
        .query_row("SELECT sqlcipher_export('encrypted')", [], |_| Ok(()))
        .map_err(|_| ERROR)?;
    source
        .execute_batch("PRAGMA encrypted.user_version=1; DETACH DATABASE encrypted;")
        .map_err(|_| ERROR)?;
    let copy = open(&tmp, key)?;
    if copy
        .query_row("SELECT count(*) FROM sessions", [], |r| r.get::<_, i64>(0))
        .map_err(|_| ERROR)?
        != count
    {
        return Err(ERROR);
    }
    drop(copy);
    std::fs::rename(tmp, target).map_err(|_| ERROR)
}
#[test]
fn migration() {
    let old = std::env::temp_dir().join(format!("{}.sqlite", uuid::Uuid::now_v7()));
    let new = old.with_extension("cipher");
    Connection::open(&old)
        .unwrap()
        .execute_batch(include_str!("001.sql"))
        .unwrap();
    migrate(&old, &new, &"12".repeat(32)).unwrap();
    assert!(open(&new, &"34".repeat(32)).is_err());
    assert!(open(&new, &"12".repeat(32)).is_ok());
    for file in [old, new] {
        std::fs::remove_file(file).unwrap()
    }
}
