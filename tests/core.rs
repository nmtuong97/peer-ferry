use anyhow::{Result,bail};
use peerferry::{
    config::{self,Config},
    mcp,
    protocol::{self,Kind,Message,Outcome,MAX_AGE},
    store::Store,
    transport::{self,Transport},
    worker::{self,Runtime},
};
use serde_json::{json,Value};
use std::{cell::Cell,fs,io::Cursor,path::{Path,PathBuf}};
use tempfile::TempDir;

fn c(node:&str,peer:&str)->Config {
    Config{node:node.into(),peer:peer.into(),target:format!("PeerFerry-{peer}"),
        localsend:if cfg!(windows){PathBuf::from("localsend-cli.exe")}else{PathBuf::from("localsend-cli")},
        codex:if cfg!(windows){PathBuf::from("codex.exe")}else{PathBuf::from("codex")}}
}
fn setup()->Result<(TempDir,Config,Config,[u8;32])> {
    let root=tempfile::tempdir()?;
    let a=c("mac","windows");
    let b=c("windows","mac");
    let key=[3;32];
    config::init(&root.path().join("a"),&a,&key)?;
    config::init(&root.path().join("b"),&b,&key)?;
    Ok((root,a,b,key))
}
struct Disk<'a>(&'a Path);
impl Transport for Disk<'_> {
    fn send(&self,bytes:&[u8])->Result<()> {
        fs::write(self.0.join("inbox").join(format!("{}.pf",uuid::Uuid::new_v4())),bytes)?;
        Ok(())
    }
}
struct Offline;
impl Transport for Offline {fn send(&self,_:&[u8])->Result<()>{bail!("offline")}}
struct Fake<'a>(&'a Cell<u32>);
impl Runtime for Fake<'_> {
    fn run(&self,prompt:&str)->Result<String>{
        self.0.set(self.0.get()+1);
        Ok(format!("reviewed: {prompt}"))
    }
}
#[test]
fn envelope_authentication_direction_expiration_and_unicode()->Result<()> {
    let (_root,a,b,key)=setup()?;
    let msg=Message::new(&a,Kind::Message,"Xin chào".into(),None,None)?;
    let bytes=protocol::seal(&key,&msg)?;
    assert_eq!(protocol::open(&key,&b,&bytes,protocol::now())?,msg);
    assert!(protocol::open(&[4;32],&b,&bytes,protocol::now()).is_err());
    assert!(protocol::open(&key,&a,&bytes,protocol::now()).is_err());
    assert!(protocol::open(&key,&b,&bytes,protocol::now()+MAX_AGE+2).is_err());
    assert!(protocol::open(&key,&b,&bytes[..bytes.len()/2],protocol::now()).is_err());
    let mut tampered:Value=serde_json::from_slice(&bytes)?;
    let mut ciphertext=tampered["ciphertext"].as_str().unwrap().to_owned();
    let first=if ciphertext.starts_with('0'){"1"}else{"0"};
    ciphertext.replace_range(..1,first);
    tampered["ciphertext"]=json!(ciphertext);
    assert!(protocol::open(&key,&b,&serde_json::to_vec(&tampered)?,protocol::now()).is_err());
    assert_eq!(protocol::truncate_text("Tiếng Việt",3),"Ti");
    assert!(!String::from_utf8(bytes)?.contains("Xin chào"));
    Ok(())
}
#[test]
fn delivery_ack_and_restart_both_directions()->Result<()> {
    let (root,a,b,key)=setup()?;
    let ar=root.path().join("a");let br=root.path().join("b");
    let mut sa=Store::open(&ar)?;let mut sb=Store::open(&br)?;
    let id=sa.enqueue(&a,Kind::Message,"hello".into())?;
    assert!(transport::tick(&mut sa,&a,&key,&ar,&Disk(&br))?);
    assert_eq!(sa.get(id)?.unwrap().state,"awaiting_ack");
    drop(sa);
    let mut sa=Store::open(&ar)?;
    assert!(transport::tick(&mut sb,&b,&key,&br,&Disk(&ar))?);
    transport::tick(&mut sa,&a,&key,&ar,&Disk(&br))?;
    assert_eq!(sa.get(id)?.unwrap().state,"delivered");
    assert_eq!(sb.get(id)?.unwrap().message.text,"hello");
    let back=sb.enqueue(&b,Kind::Message,"chào Mac".into())?;
    transport::tick(&mut sb,&b,&key,&br,&Disk(&ar))?;
    transport::tick(&mut sa,&a,&key,&ar,&Disk(&br))?;
    transport::tick(&mut sb,&b,&key,&br,&Disk(&ar))?;
    assert_eq!(sb.get(back)?.unwrap().state,"delivered");
    Ok(())
}
#[test]
fn offline_retry_is_persistent()->Result<()> {
    let (root,a,_b,key)=setup()?;
    let ar=root.path().join("a");let br=root.path().join("b");
    let mut sa=Store::open(&ar)?;
    let id=sa.enqueue(&a,Kind::Message,"retry".into())?;
    transport::tick(&mut sa,&a,&key,&ar,&Offline)?;
    assert_eq!(sa.get(id)?.unwrap().attempts,1);
    drop(sa);
    // Simulate the retry clock without sleeping.
    let db=rusqlite::Connection::open(ar.join("peerferry.sqlite3"))?;
    db.execute("UPDATE messages SET next_try=0",[])?;
    drop(db);
    let mut sa=Store::open(&ar)?;
    transport::tick(&mut sa,&a,&key,&ar,&Disk(&br))?;
    assert_eq!(sa.get(id)?.unwrap().attempts,2);
    assert_eq!(sa.get(id)?.unwrap().state,"awaiting_ack");
    Ok(())
}
#[test]
fn approved_worker_deduplicates_and_returns_result()->Result<()> {
    let (root,a,b,key)=setup()?;
    let ar=root.path().join("a");let br=root.path().join("b");
    let mut sa=Store::open(&ar)?;let mut sb=Store::open(&br)?;
    let id=sa.enqueue(&a,Kind::Task,"review".into())?;
    let msg=sa.get(id)?.unwrap().message;
    assert!(sb.ingest(&b,&msg)?);
    assert!(!sb.ingest(&b,&msg)?);
    assert_eq!(sb.get(id)?.unwrap().state,"pending");
    let count=Cell::new(0);
    worker::run_approved(&mut sb,&b,&br,id,&Fake(&count))?;
    drop(sb);
    let mut sb=Store::open(&br)?;
    assert!(!sb.ingest(&b,&msg)?);
    assert!(worker::run_approved(&mut sb,&b,&br,id,&Fake(&count)).is_err());
    assert_eq!(count.get(),1);
    for _ in 0..3 {
        transport::tick(&mut sb,&b,&key,&br,&Disk(&ar))?;
        transport::tick(&mut sa,&a,&key,&ar,&Disk(&br))?;
    }
    assert_eq!(sa.get(id)?.unwrap().state,"succeeded");
    assert_eq!(sa.results(id)?[0].message.outcome,Some(Outcome::Succeeded));
    assert_eq!(sa.results(id)?[0].message.text,"reviewed: review");
    Ok(())
}
#[test]
fn interrupted_task_never_reruns()->Result<()> {
    let (root,a,b,_)=setup()?;
    let br=root.path().join("b");
    let mut sb=Store::open(&br)?;
    let msg=Message::new(&a,Kind::Task,"test".into(),None,None)?;
    sb.ingest(&b,&msg)?;
    assert!(sb.claim(msg.id)?.is_some());
    drop(sb);
    let mut sb=Store::open(&br)?;
    assert_eq!(worker::recover(&mut sb,&b,&br)?,1);
    assert_eq!(sb.get(msg.id)?.unwrap().state,"unknown");
    assert!(sb.claim(msg.id)?.is_none());
    assert_eq!(sb.results(msg.id)?[0].message.outcome,Some(Outcome::Unknown));
    Ok(())
}
#[test]
fn reject_bad_correlation_conflicting_id_and_oversize()->Result<()> {
    let (root,a,b,_)=setup()?;
    let mut sb=Store::open(&root.path().join("b"))?;
    let bad=Message::new(&a,Kind::Ack,String::new(),Some(uuid::Uuid::new_v4()),None)?;
    assert!(sb.ingest(&b,&bad).is_err());
    let mut message=Message::new(&a,Kind::Message,"first".into(),None,None)?;
    sb.ingest(&b,&message)?;
    message.text="changed".into();
    assert!(sb.ingest(&b,&message).is_err());
    assert!(Message::new(&a,Kind::Task,"x".repeat(protocol::MAX_TEXT+1),None,None).is_err());
    Ok(())
}
#[test]
fn mcp_stdio_contract()->Result<()> {
    let (root,a,_b,_)=setup()?;
    let store=Store::open(&root.path().join("a"))?;
    let requests=[
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"send_message","arguments":{"text":"hello"}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"delegate_task","arguments":{"text":"review","shell":"no"}}}),
    ];
    let stream=requests.iter().map(|x|x.to_string()+"\n").collect::<String>();
    let mut output=Vec::new();
    mcp::serve(&store,&a,Cursor::new(stream),&mut output)?;
    let responses=String::from_utf8(output)?.lines().map(serde_json::from_str).collect::<serde_json::Result<Vec<Value>>>()?;
    assert_eq!(responses.len(),4);
    assert_eq!(responses[0]["result"]["protocolVersion"],"2025-06-18");
    assert_eq!(responses[1]["result"]["tools"].as_array().unwrap().len(),7);
    assert_eq!(responses[2]["result"]["structuredContent"]["state"],"queued");
    assert_eq!(responses[3]["result"]["isError"],true);
    Ok(())
}
#[test]
fn singleton_and_config_reinit_protection()->Result<()> {
    let (root,a,_b,key)=setup()?;
    let ar=root.path().join("a");
    assert!(config::init(&ar,&a,&key).is_err());
    let lock=config::singleton(&ar,"daemon")?;
    assert!(config::singleton(&ar,"daemon").is_err());
    drop(lock);
    assert!(config::singleton(&ar,"daemon").is_ok());
    Ok(())
}
