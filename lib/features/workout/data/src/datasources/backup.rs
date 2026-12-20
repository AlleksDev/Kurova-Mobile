use crate::models::Record;
use kurova_workout_domain::entities::*;
use reqwest::blocking::Client;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::env;
const ERROR: &str = "No se completó la sincronización. Tus series siguen en el dispositivo.";
#[cfg(target_os = "android")]
pub static TOKEN: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
fn token() -> Option<String> {
    #[cfg(target_os = "android")]
    {
        TOKEN.lock().ok()?.clone()
    }
    #[cfg(not(target_os = "android"))]
    {
        env::var("KUROVA_TOKEN").ok()
    }
}
pub fn destination() -> Option<String> {
    let url = env::var("KUROVA_API")
        .ok()
        .or_else(|| option_env!("KUROVA_API").map(String::from))?;
    let parsed = reqwest::Url::parse(&url).ok()?;
    if !(parsed.scheme() == "https"
        || (parsed.scheme() == "http" && parsed.host_str() == Some("127.0.0.1")))
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || token()?.len() < 32
    {
        return None;
    }
    Some(url.trim_end_matches('/').to_owned())
}
pub fn run(db: &mut Connection, base: &str) -> Result<()> {
    static GATE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = GATE.try_lock().map_err(|_| ERROR)?;
    let token = token().ok_or(ERROR)?;
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|_| ERROR)?;
    let get = |route: &str| {
        client
            .get(format!("{base}/v1/sync/{route}"))
            .bearer_auth(&token)
    };
    let identity: Value = get("identity")
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.json())
        .map_err(|_| ERROR)?;
    let owner = identity["owner"]
        .as_str()
        .ok_or(ERROR)?
        .parse::<uuid::Uuid>()
        .map_err(|_| ERROR)?;
    let scope = format!("{base}/{owner}");
    {
        let tx = db.transaction().map_err(|_| ERROR)?;
        let known: Option<String> = tx
            .query_row("SELECT owner FROM sync_state", [], |r| r.get(0))
            .optional()
            .map_err(|_| ERROR)?;
        match known {
            None => {
                tx.execute("INSERT INTO sync_state(id,owner) VALUES(1,?)", [&scope])
                    .map_err(|_| ERROR)?;
                tx.execute("INSERT INTO outbox SELECT id FROM sessions WHERE json_extract(record,'$.finished') IS NOT NULL",[]).map_err(|_|ERROR)?;
            }
            Some(old) if old != scope => return Err("El perfil pertenece a otra cuenta."),
            _ => {}
        }
        tx.commit().map_err(|_| ERROR)?;
    }
    loop {
        let next=db.query_row("SELECT s.id,record FROM sessions s JOIN outbox o ON s.id=o.id ORDER BY seq LIMIT 1",[],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).optional().map_err(|_|ERROR)?;
        let Some((id, raw)) = next else { break };
        let payload: Record = serde_json::from_str(&raw).map_err(|_| ERROR)?;
        let op = json!({"entity":"workout","action":"create","entity_id":id,"op_id":id,"base_version":0,"payload":payload});
        let ack: Value = client
            .post(format!("{base}/v1/sync/push"))
            .bearer_auth(&token)
            .json(&json!({"operations":[op]}))
            .send()
            .and_then(|r| r.error_for_status())
            .and_then(|r| r.json())
            .map_err(|_| ERROR)?;
        let result = &ack["results"][0];
        if result["op_id"] != id
            || !matches!(result["status"].as_str(), Some("duplicate" | "applied"))
        {
            return Err(ERROR);
        }
        db.execute("DELETE FROM outbox WHERE id=?", [id])
            .map_err(|_| ERROR)?;
    }
    let mut cursor: Option<String> = db
        .query_row("SELECT cursor FROM sync_state", [], |r| r.get(0))
        .map_err(|_| ERROR)?;
    let mut reset = false;
    loop {
        let mut req = get("pull");
        if let Some(ref c) = cursor {
            req = req.query(&[("cursor", c)])
        }
        let response = req.send().map_err(|_| ERROR)?;
        if response.status().as_u16() == 410 && !reset {
            cursor = None;
            reset = true;
            continue;
        }
        let page: Value = response
            .error_for_status()
            .and_then(|r| r.json())
            .map_err(|_| ERROR)?;
        let changes = page["changes"].as_array().ok_or(ERROR)?;
        let next = page["next_cursor"].as_str().map(String::from);
        let more = page["has_more"].as_bool().ok_or(ERROR)?;
        if more && (next == cursor || next.is_none()) {
            return Err(ERROR);
        }
        let tx = db.transaction().map_err(|_| ERROR)?;
        for event in changes {
            let id = event["entity_id"]
                .as_str()
                .ok_or(ERROR)?
                .parse::<uuid::Uuid>()
                .map_err(|_| ERROR)?
                .to_string();
            let mut payload = event["payload"].clone();
            payload["id"] = json!(id);
            let row: Record = serde_json::from_value(payload).map_err(|_| ERROR)?;
            if row.finished.is_none() || row.sets.is_empty() {
                return Err(ERROR);
            }
            let data = serde_json::to_string(&row).map_err(|_| ERROR)?;
            let old: Option<String> = tx
                .query_row("SELECT record FROM sessions WHERE id=?", [&id], |r| {
                    r.get(0)
                })
                .optional()
                .map_err(|_| ERROR)?;
            if let Some(old) = old {
                if old != data {
                    return Err(
                        "La sesión local difiere de la remota. Se conservaron ambas copias.",
                    );
                }
            } else {
                tx.execute(
                    "INSERT INTO sessions(id,record) VALUES(?,?)",
                    params![id, data],
                )
                .map_err(|_| ERROR)?;
                tx.execute("UPDATE preferences SET revision=revision+1", [])
                    .map_err(|_| ERROR)?;
            }
        }
        tx.execute("UPDATE sync_state SET cursor=?", [&next])
            .map_err(|_| ERROR)?;
        tx.commit().map_err(|_| ERROR)?;
        if !more {
            break;
        }
        cursor = next;
    }
    Ok(())
}
