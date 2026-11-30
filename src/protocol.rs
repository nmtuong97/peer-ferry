use crate::config::{valid_node, Config};
use anyhow::{anyhow, ensure, Context, Result};
use chacha20poly1305::{aead::{Aead, KeyInit, Payload}, XChaCha20Poly1305, XNonce};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const VERSION: u8 = 1;
pub const MAX_TEXT: usize = 16_000;
pub const MAX_PACKET: usize = 256 * 1024;
pub const MAX_AGE: i64 = 86_400;
const AAD: &[u8] = b"peerferry-envelope-v1";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Message, Task, Ack, Result }

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self { Self::Message => "message", Self::Task => "task", Self::Ack => "ack", Self::Result => "result" }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Outcome { Succeeded, Failed, Unknown }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub version: u8,
    pub id: Uuid,
    pub from: String,
    pub to: String,
    pub kind: Kind,
    pub created: i64,
    pub reply_to: Option<Uuid>,
    pub text: String,
    pub outcome: Option<Outcome>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: u8,
    nonce: String,
    ciphertext: String,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64
}

impl Message {
    pub fn new(config: &Config, kind: Kind, text: String, reply_to: Option<Uuid>, outcome: Option<Outcome>) -> Result<Self> {
        let message = Self { version: VERSION, id: Uuid::new_v4(), from: config.node.clone(), to: config.peer.clone(), kind, created: now(), reply_to, text, outcome };
        message.validate(now())?;
        Ok(message)
    }

    pub fn validate(&self, current: i64) -> Result<()> {
        ensure!(self.version == VERSION && !self.id.is_nil(), "Unsupported version or ID");
        ensure!(valid_node(&self.from) && valid_node(&self.to) && self.from != self.to, "Invalid node IDs");
        ensure!(self.created >= current.saturating_sub(MAX_AGE) && self.created <= current.saturating_add(300), "Expired message or clock skew");
        ensure!(self.text.len() <= MAX_TEXT, "Message exceeds byte limit");
        ensure!(!self.reply_to.is_some_and(|id| id.is_nil() || id == self.id), "Invalid correlation ID");
        match self.kind {
            Kind::Message | Kind::Task => ensure!(self.reply_to.is_none() && self.outcome.is_none() && !self.text.trim().is_empty(), "Invalid message or task"),
            Kind::Ack => ensure!(self.reply_to.is_some() && self.outcome.is_none() && self.text.is_empty(), "Invalid acknowledgment"),
            Kind::Result => ensure!(self.reply_to.is_some() && self.outcome.is_some(), "Invalid result"),
        }
        Ok(())
    }
}

pub fn seal(key: &[u8; 32], message: &Message) -> Result<Vec<u8>> {
    message.validate(now())?;
    let cipher = XChaCha20Poly1305::new(key.into());
    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut nonce);
    let plaintext = serde_json::to_vec(message)?;
    let ciphertext = cipher.encrypt(XNonce::from_slice(&nonce), Payload { msg: &plaintext, aad: AAD }).map_err(|_| anyhow!("Encryption failed"))?;
    let bytes = serde_json::to_vec(&Envelope { version: VERSION, nonce: hex::encode(nonce), ciphertext: hex::encode(ciphertext) })?;
    ensure!(bytes.len() <= MAX_PACKET, "Envelope exceeds size limit");
    Ok(bytes)
}

pub fn open(key: &[u8; 32], config: &Config, raw: &[u8], current: i64) -> Result<Message> {
    ensure!(raw.len() <= MAX_PACKET, "Envelope exceeds size limit");
    let envelope: Envelope = serde_json::from_slice(raw).context("Invalid envelope")?;
    ensure!(envelope.version == VERSION, "Unsupported envelope");
    let nonce = hex::decode(envelope.nonce)?;
    ensure!(nonce.len() == 24, "Invalid nonce");
    let ciphertext = hex::decode(envelope.ciphertext)?;
    let cipher = XChaCha20Poly1305::new(key.into());
    let plaintext = cipher.decrypt(XNonce::from_slice(&nonce), Payload { msg: &ciphertext, aad: AAD }).map_err(|_| anyhow!("Authentication failed"))?;
    let message: Message = serde_json::from_slice(&plaintext).context("Invalid authenticated message")?;
    message.validate(current)?;
    ensure!(message.from == config.peer && message.to == config.node, "Unexpected sender or recipient");
    Ok(message)
}

pub fn truncate_text(s: &str, max: usize) -> String {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_owned()
}
