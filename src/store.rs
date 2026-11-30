use crate::{
    config::Config,
    protocol::{now, Kind, Message, Outcome, MAX_AGE},
};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::Serialize;
use std::{path::Path, time::Duration};
use uuid::Uuid;

const MAX_ATTEMPTS: i64 = 12;
const COLUMNS: &str = "message,direction,state,attempts,next_try,error";
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS messages (
 id TEXT PRIMARY KEY,
 direction TEXT NOT NULL CHECK(direction IN ('in','out')),
 kind TEXT NOT NULL,
 reply_to TEXT,
 created INTEGER NOT NULL,
 message TEXT NOT NULL,
 state TEXT NOT NULL,
 attempts INTEGER NOT NULL DEFAULT 0,
 next_try INTEGER NOT NULL DEFAULT 0,
 error TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS queue_idx ON messages(direction,state,next_try);
CREATE INDEX IF NOT EXISTS replies_idx ON messages(reply_to,kind);
CREATE TABLE IF NOT EXISTS metadata (key TEXT PRIMARY KEY, value TEXT NOT NULL);
";

pub struct Store { db: Connection }

#[derive(Debug, Clone, Serialize)]
pub struct Record {
    pub message: Message,
    pub direction: String,
    pub state: String,
    pub attempts: i64,
    pub next_try: i64,
    pub error: String,
}

fn read_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Record> {
    let raw: String = row.get(0)?;
    let message = serde_json::from_str(&raw).map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))?;
    Ok(Record { message, direction: row.get(1)?, state: row.get(2)?, attempts: row.get(3)?, next_try: row.get(4)?, error: row.get(5)? })
}

fn insert(db: &Connection, m: &Message, direction: &str, state: &str) -> Result<()> {
    db.execute("INSERT INTO messages (id,direction,kind,reply_to,created,message,state) VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![m.id.to_string(), direction, m.kind.as_str(), m.reply_to.map(|v|v.to_string()), m.created, serde_json::to_string(m)?, state])?;
    Ok(())
}

fn get(db: &Connection, id: Uuid) -> Result<Option<Record>> {
    Ok(db.query_row(&format!("SELECT {COLUMNS} FROM messages WHERE id=?1"), [id.to_string()], read_row).optional()?)
}

fn queue_ack(tx: &Transaction<'_>, config: &Config, id: Uuid) -> Result<()> {
    // Keep at most one outstanding ACK per message; a duplicate after a successful ACK
    // creates a fresh ACK, so a lost acknowledgment can be recovered.
    let pending: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM messages WHERE direction='out' AND kind='ack' AND reply_to=?1 AND state='queued')", [id.to_string()], |r| r.get(0))?;
    if !pending { insert(tx, &Message::new(config, Kind::Ack, String::new(), Some(id), None)?, "out", "queued")?; }
    Ok(())
}

impl Store {
    pub fn open(root: &Path) -> Result<Self> {
        let db = Connection::open(root.join("peerferry.sqlite3"))?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "FULL")?;
        db.execute_batch(SCHEMA)?;
        Ok(Self { db })
    }

    pub fn enqueue(&self, config: &Config, kind: Kind, text: String) -> Result<Uuid> {
        ensure!(matches!(kind, Kind::Message | Kind::Task), "Only messages and tasks may be submitted");
        let message = Message::new(config, kind, text, None, None)?;
        // Bound active user submissions; completed history is retained for deduplication.
        let tx = Transaction::new_unchecked(&self.db, TransactionBehavior::Immediate)?;
        let count: i64 = tx.query_row("SELECT COUNT(*) FROM messages WHERE direction='out' AND kind IN ('message','task') AND state IN ('queued','awaiting_ack')", [], |r|r.get(0))?;
        ensure!(count < 256, "Outgoing queue full");
        insert(&tx, &message, "out", "queued")?;
        tx.commit()?;
        Ok(message.id)
    }

    pub fn ingest(&mut self, config: &Config, message: &Message) -> Result<bool> {
        message.validate(now())?;
        ensure!(message.from == config.peer && message.to == config.node, "Wrong peer");
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(previous) = get(&tx, message.id)? {
            ensure!(previous.direction == "in" && previous.message == *message, "Conflicting message ID");
            if message.kind != Kind::Ack { queue_ack(&tx, config, message.id)?; }
            tx.commit()?;
            return Ok(false);
        }
        match message.kind {
            Kind::Ack | Kind::Result => {
                let correlation = message.reply_to.context("Missing correlation ID")?;
                let original = get(&tx, correlation)?.context("Unknown correlation ID")?;
                ensure!(original.direction == "out" && original.message.kind != Kind::Ack, "Invalid correlation");
                if message.kind == Kind::Result {
                    ensure!(original.message.kind == Kind::Task, "Result must refer to a task");
                    let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM messages WHERE direction='in' AND kind='result' AND reply_to=?1)", [correlation.to_string()], |r|r.get(0))?;
                    ensure!(!exists, "Task already has a result");
                }
                insert(&tx, message, "in", "received")?;
                if message.kind == Kind::Ack {
                    tx.execute("UPDATE messages SET state='delivered',error='' WHERE id=?1 AND state IN ('queued','awaiting_ack','delivery_unknown')", [correlation.to_string()])?;
                } else {
                    let state = match message.outcome.context("Missing outcome")? {
                        Outcome::Succeeded => "succeeded", Outcome::Failed => "failed", Outcome::Unknown => "unknown"
                    };
                    tx.execute("UPDATE messages SET state=?1,error='' WHERE id=?2", params![state, correlation.to_string()])?;
                    queue_ack(&tx, config, message.id)?;
                }
            }
            Kind::Message | Kind::Task => {
                if message.kind == Kind::Task {
                    let pending: i64 = tx.query_row("SELECT COUNT(*) FROM messages WHERE direction='in' AND kind='task' AND state IN ('pending','running')", [], |r|r.get(0))?;
                    ensure!(pending < 128, "Inbound task queue full");
                }
                insert(&tx, message, "in", if message.kind == Kind::Task { "pending" } else { "received" })?;
                queue_ack(&tx, config, message.id)?;
            }
        }
        tx.commit()?;
        Ok(true)
    }

    pub fn next_send(&self) -> Result<Option<Record>> {
        let current = now();
        self.db.execute("UPDATE messages SET state='delivery_unknown',error='retry limit or expiration' WHERE direction='out' AND state IN ('queued','awaiting_ack') AND (created<?1 OR (attempts>=?2 AND next_try<=?3))", params![current-MAX_AGE,MAX_ATTEMPTS,current])?;
        Ok(self.db.query_row(&format!("SELECT {COLUMNS} FROM messages WHERE direction='out' AND state IN ('queued','awaiting_ack') AND next_try<=?1 AND attempts<?2 ORDER BY CASE WHEN kind='ack' THEN 0 ELSE 1 END, created,rowid LIMIT 1"), params![current,MAX_ATTEMPTS], read_row).optional()?)
    }

    pub fn sent(&self, record: &Record, success: bool) -> Result<()> {
        let attempt = record.attempts+1;
        let state = if success && record.message.kind == Kind::Ack { "ack_sent" } else if success { "awaiting_ack" } else { "queued" };
        let delay = (5_i64 * (1_i64 << (attempt-1).clamp(0,6) as u32)).min(300);
        self.db.execute("UPDATE messages SET state=?1,attempts=?2,next_try=?3,error=?4 WHERE id=?5 AND state IN ('queued','awaiting_ack') AND attempts=?6",
            params![state,attempt,now()+delay,if success {""} else {"transport failed"},record.message.id.to_string(),record.attempts])?;
        Ok(())
    }

    pub fn get(&self, id: Uuid) -> Result<Option<Record>> { get(&self.db,id) }

    pub fn list(&self, limit: usize) -> Result<Vec<Record>> {
        ensure!((1..=50).contains(&limit), "Limit must be 1–50");
        let mut stmt = self.db.prepare(&format!("SELECT {COLUMNS} FROM messages WHERE kind!='ack' ORDER BY created DESC,rowid DESC LIMIT ?1"))?;
        let result = stmt.query_map([limit as i64],read_row)?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(result)
    }

    pub fn results(&self, id: Uuid) -> Result<Vec<Record>> {
        let mut stmt = self.db.prepare(&format!("SELECT {COLUMNS} FROM messages WHERE kind='result' AND reply_to=?1 ORDER BY created,rowid"))?;
        let result = stmt.query_map([id.to_string()],read_row)?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(result)
    }

    pub fn next_task(&self) -> Result<Option<Uuid>> {
        let id: Option<String> = self.db.query_row("SELECT id FROM messages WHERE direction='in' AND kind='task' AND state='pending' AND created>=?1 ORDER BY created,rowid LIMIT 1", [now()-MAX_AGE], |r|r.get(0)).optional()?;
        id.map(|s|Uuid::parse_str(&s).map_err(Into::into)).transpose()
    }

    pub fn expire_pending(&mut self, config: &Config) -> Result<()> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let ids = {
            let mut stmt = tx.prepare("SELECT id FROM messages WHERE direction='in' AND kind='task' AND state='pending' AND created<?1 LIMIT 128")?;
            let rows = stmt.query_map([now()-MAX_AGE], |r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
            rows
        };
        for id in ids {
            let uuid = Uuid::parse_str(&id)?;
            insert(&tx,&Message::new(config,Kind::Result,"Task expired before local execution.".into(),Some(uuid),Some(Outcome::Failed))?,"out","queued")?;
            tx.execute("UPDATE messages SET state='failed' WHERE id=?1 AND state='pending'", [id])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn claim(&mut self, id: Uuid) -> Result<Option<Record>> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let record = get(&tx, id)?;
        let eligible = record.as_ref().is_some_and(|r|r.direction=="in" && r.message.kind==Kind::Task && r.state=="pending" && r.message.created>=now()-MAX_AGE);
        if !eligible { return Ok(None); }
        tx.execute("UPDATE messages SET state='running' WHERE id=?1 AND state='pending'", [id.to_string()])?;
        tx.commit()?;
        Ok(record)
    }

    pub fn finish(&mut self, config: &Config, id: Uuid, outcome: Outcome, text: String) -> Result<()> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let task = get(&tx,id)?.context("Missing task")?;
        ensure!(task.direction=="in" && task.message.kind==Kind::Task && task.state=="running", "Task not running");
        let state = match outcome { Outcome::Succeeded=>"succeeded", Outcome::Failed=>"failed", Outcome::Unknown=>"unknown" };
        insert(&tx,&Message::new(config,Kind::Result,text,Some(id),Some(outcome))?,"out","queued")?;
        tx.execute("UPDATE messages SET state=?1 WHERE id=?2",params![state,id.to_string()])?;
        tx.commit()?;
        Ok(())
    }

    pub fn interrupted(&self) -> Result<Vec<Uuid>> {
        let mut stmt = self.db.prepare("SELECT id FROM messages WHERE direction='in' AND kind='task' AND state='running'")?;
        let ids = stmt.query_map([],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        ids.iter().map(|id|Uuid::parse_str(id).map_err(Into::into)).collect()
    }
}
