use crate::models::*;
use kurova_workout_domain::{entities::*, use_cases::apply};
use rusqlite::{Connection, params};
use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;
mod backup;
#[cfg(target_os = "android")]
pub fn authorize(token: Option<String>) {
    if let Ok(mut login) = backup::TOKEN.lock() {
        *login = token;
    }
}
mod cipher;
#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
struct Settings {
    plans: Vec<PlanData>,
    live: PlanData,
    dark: Option<bool>,
    notes: std::collections::BTreeMap<String, String>,
    routine: Vec<String>,
    alias: String,
    weekly_goal: u8,
    gym: String,
    rest: u16,
    rest_end: i64,
    paused: i64,
    pause_ms: i64,
    auto: bool,
}
const ERROR: &str = "No se pudo guardar en el dispositivo.";
pub fn journal(path: &Path, key: &str, request: &str) -> Result<String> {
    let (revision, command): (u64, Request) = serde_json::from_str(request).map_err(|_| ERROR)?;
    if path.file_name().and_then(|s| s.to_str()) == Some("guest-v2.sqlite") {
        cipher::migrate(&path.with_file_name("guest.sqlite"), path, key)?;
    }
    let mut db = cipher::open(path, key)?;
    let version: i32 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|_| ERROR)?;
    match version {
        0 => db
            .execute_batch(include_str!("001.sql"))
            .map_err(|_| ERROR)?,
        1 | 2 => {}
        _ => return Err(ERROR),
    }
    if version < 2 {
        db.execute_batch(include_str!("002.sql"))
            .map_err(|_| ERROR)?;
    }
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|_| ERROR)?;
    let (v, pounds) = tx
        .query_row(
            "SELECT revision,pounds FROM preferences WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| ERROR)?;
    let options: String = tx
        .query_row("SELECT data FROM options", [], |r| r.get(0))
        .map_err(|_| ERROR)?;
    let saved: Settings = serde_json::from_str(&options).map_err(|_| ERROR)?;
    let mut book = Book {
        login_available: cfg!(target_os = "android")
            && option_env!("KUROVA_ISSUER").is_some()
            && option_env!("KUROVA_CLIENT").is_some()
            && option_env!("KUROVA_API").is_some(),
        routine: saved.routine,
        plans: saved.plans.into_iter().map(Into::into).collect(),
        live: saved.live.into(),
        dark: saved.dark,
        notes: saved.notes,
        alias: saved.alias,
        weekly_goal: saved.weekly_goal,
        gym: saved.gym,
        rest: saved.rest,
        rest_end: saved.rest_end,
        paused: saved.paused,
        pause_ms: saved.pause_ms,
        auto: saved.auto,
        revision: v,
        pounds,
        destination: backup::destination(),
        sessions: vec![],
    };
    {
        let mut stmt = tx
            .prepare("SELECT record FROM sessions ORDER BY json_extract(record,'$.finished') IS NULL,json_extract(record,'$.finished'),seq")
            .map_err(|_| ERROR)?;
        for row in stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|_| ERROR)?
        {
            book.sessions.push(
                serde_json::from_str::<Record>(&row.map_err(|_| ERROR)?)
                    .map_err(|_| ERROR)?
                    .into(),
            )
        }
    }
    book.upgrade();
    let action = match command {
        Request::SignIn => Action::Load,
        Request::SignOut => Action::Auto(false),
        other => Action::from(other),
    };
    if matches!(action, Action::Backup) {
        tx.commit().map_err(|_| ERROR)?;
        if revision != book.revision {
            return Err(ERROR);
        }
        backup::run(&mut db, book.destination.as_deref().ok_or(ERROR)?)?;
        drop(db);
        return journal(path, key, r#"[0,"Load"]"#);
    }
    let cancel = matches!(action, Action::Cancel)
        .then(|| book.active().map(|s| s.id.clone()))
        .flatten();
    let update = matches!(
        action,
        Action::Start
            | Action::Begin(_)
            | Action::Record(_)
            | Action::Complete(_)
            | Action::Correct(..)
            | Action::Remove(_)
            | Action::Add(_)
            | Action::Undo
            | Action::Finish
    );
    apply(
        &mut book,
        revision,
        action,
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| ERROR)?
            .as_millis() as i64,
        || Uuid::now_v7().to_string(),
    )?;
    if v != book.revision {
        tx.execute(
            "UPDATE preferences SET revision=?,pounds=? WHERE id=1",
            params![book.revision, book.pounds],
        )
        .map_err(|_| ERROR)?;
        let saved = Settings {
            routine: vec![],
            plans: book.plans.iter().cloned().map(Into::into).collect(),
            live: book.live.clone().into(),
            dark: book.dark,
            notes: book.notes.clone(),
            alias: book.alias.clone(),
            weekly_goal: book.weekly_goal,
            gym: book.gym.clone(),
            rest: book.rest,
            rest_end: book.rest_end,
            paused: book.paused,
            pause_ms: book.pause_ms,
            auto: book.auto,
        };
        tx.execute(
            "UPDATE options SET data=?",
            [serde_json::to_string(&saved).map_err(|_| ERROR)?],
        )
        .map_err(|_| ERROR)?;
        if let Some(id) = cancel {
            tx.execute(
                "DELETE FROM sessions WHERE id=? AND json_extract(record,'$.finished') IS NULL",
                [id],
            )
            .map_err(|_| ERROR)?;
        }
        if update {
            let s = book.sessions.last().ok_or(ERROR)?;
            tx.execute("INSERT INTO sessions(id,record) VALUES(?,?) ON CONFLICT(id) DO UPDATE SET record=excluded.record",params![s.id,serde_json::to_string(&Record::from(s)).map_err(|_|ERROR)?]).map_err(|_|ERROR)?;
        }
    }
    tx.commit().map_err(|_| ERROR)?;
    encode(&book)
}
#[test]
fn reopen() {
    let path = std::env::temp_dir().join(format!("{}.sqlite", Uuid::now_v7()));
    journal(&path, &"ab".repeat(32), r#"[0,"Start"]"#).unwrap();
    let add = r#"[1,{"Add":{"exercise":"Sentadilla","grams":72500,"reps":8}}]"#;
    let saved = journal(&path, &"ab".repeat(32), add).unwrap();
    assert!(journal(&path, &"ab".repeat(32), add).is_err());
    assert_eq!(
        saved,
        journal(&path, &"ab".repeat(32), r#"[0,"Load"]"#).unwrap()
    );
    journal(&path, &"ab".repeat(32), r#"[2,{"Unit":true}]"#).unwrap();
    let final_state = journal(&path, &"ab".repeat(32), r#"[3,"Finish"]"#).unwrap();
    let b: Book = serde_json::from_str::<Snapshot>(&final_state)
        .unwrap()
        .into();
    assert!(b.pounds && b.active().is_none());
    assert_eq!(b.sessions[0].sets[0].grams, 72500);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a disposable Kurova API and test token"]
fn backup_roundtrip() {
    let path = std::env::temp_dir().join(format!("{}.sqlite", Uuid::now_v7()));
    journal(&path, &"ab".repeat(32), r#"[0,"Start"]"#).unwrap();
    journal(
        &path,
        &"ab".repeat(32),
        r#"[1,{"Add":{"exercise":"Sentadilla","grams":72500,"reps":8}}]"#,
    )
    .unwrap();
    let book: Snapshot =
        serde_json::from_str(&journal(&path, &"ab".repeat(32), r#"[2,"Finish"]"#).unwrap())
            .unwrap();
    for _ in 0..2 {
        journal(&path, &"ab".repeat(32), r#"[3,"Backup"]"#).unwrap();
    }
    let page: serde_json::Value = reqwest::blocking::Client::new()
        .get(format!("{}/v1/sync/pull", book.destination.unwrap()))
        .bearer_auth(std::env::var("KUROVA_TOKEN").unwrap())
        .send()
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .unwrap();
    let changes = page["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["entity_id"], book.sessions[0].id);
    assert_eq!(changes[0]["payload"]["sets"][0]["grams"], 72500);
    let restored = path.with_extension("restored");
    let recovered: Snapshot =
        serde_json::from_str(&journal(&restored, &"12".repeat(32), r#"[0,"Backup"]"#).unwrap())
            .unwrap();
    assert_eq!(recovered.sessions.len(), 1);
    assert_eq!(recovered.sessions[0].paused_ms, Some(0));
    assert_eq!(recovered.sessions[0].id, book.sessions[0].id);
    let local = cipher::open(&path, &"ab".repeat(32)).unwrap();
    assert_eq!(
        local
            .query_row("SELECT COUNT(*) FROM outbox", [], |r| r.get::<_, u32>(0))
            .unwrap(),
        0
    );
    drop(local);
    std::fs::remove_file(restored).unwrap();
    std::fs::remove_file(path).unwrap();
}
#[test]
fn plan_roundtrip() {
    let path = std::env::temp_dir().join(format!("{}.sqlite", Uuid::now_v7()));
    let key = "ab".repeat(32);
    let b = Book::default();
    let plan = Plan {
        name: "Pierna".into(),
        goal: "Fuerza".into(),
        description: "  Tarde  ".into(),
        days: 2,
        items: vec![b.target("Sentadilla")],
        ..Default::default()
    };
    let send = |v: u64, a: Action| -> Book {
        let input = serde_json::to_string(&(v, Request::from(a))).unwrap();
        serde_json::from_str::<Snapshot>(&journal(&path, &key, &input).unwrap())
            .unwrap()
            .into()
    };
    let key_id = send(0, Action::SavePlan(plan)).plans[0].id.clone();
    send(1, Action::Begin(key_id.clone()));
    send(2, Action::Cancel);
    assert!(send(0, Action::Load).active().is_none());
    send(3, Action::Begin(key_id));
    send(4, Action::Complete("Sentadilla".into()));
    send(5, Action::Theme(Some(true)));
    let started = send(6, Action::StartRest(45));
    assert!(started.rest_end > 0);
    send(7, Action::Note("Sentadilla".into(), "Banco 2".into()));
    send(8, Action::Finish);
    send(9, Action::EditProfile("  Eva  ".into(), 4));
    let b = send(0, Action::Load);
    assert_eq!(b.dark, Some(true));
    assert_eq!(b.alias, "Eva");
    assert_eq!(b.weekly_goal, 4);
    assert_eq!(b.notes["Sentadilla"], "Banco 2");
    assert_eq!(b.rest_end, 0);
    assert_eq!(b.plans[0].days, 2);
    assert_eq!(b.plans[0].description, "Tarde");
    assert_eq!(b.plans[0].goal, "Fuerza");
    assert!(b.plans[0].created_ms.is_some());
    assert_eq!(b.sessions.len(), 1);
    assert_eq!(b.sessions[0].sets.len(), 3);
    assert_eq!(b.sessions[0].routine.as_deref(), Some("Pierna"));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn previous_settings_need_no_invented_dates_or_targets() {
    let settings: Settings = serde_json::from_str(
        r#"{"plans":[{"id":"legacy","name":"A","days":1,"items":[]}],"alias":"Eva"}"#,
    )
    .unwrap();
    assert_eq!(settings.weekly_goal, 0);
    let plan: Plan = settings.plans.into_iter().next().unwrap().into();
    assert_eq!(plan.id, "legacy");
    assert_eq!((plan.created_ms, plan.updated_ms), (None, None));
    assert!(plan.description.is_empty() && plan.goal.is_empty());
}
