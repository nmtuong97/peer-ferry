use crate::{config::{singleton, Config}, protocol::{self, MAX_PACKET}, store::Store};
use anyhow::{ensure, Context, Result};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path,PathBuf},
    process::{Command,Stdio},
    thread,
    time::{Duration,Instant},
};
use tempfile::Builder;

pub trait Transport {
    fn send(&self, payload: &[u8]) -> Result<()>;
}

pub fn wait_bounded(child: &mut std::process::Child, duration: Duration) -> Result<bool> {
    let deadline=Instant::now()+duration;
    loop {
        if let Some(status)=child.try_wait()? { return Ok(status.success()); }
        if Instant::now()>=deadline {
            let _=child.kill();
            let _=child.wait();
            anyhow::bail!("Child process timeout");
        }
        thread::sleep(Duration::from_millis(100));
    }
}

pub struct LocalSend<'a> { pub config: &'a Config, pub root: &'a Path }

impl Transport for LocalSend<'_> {
    fn send(&self,payload:&[u8])->Result<()> {
        let mut file=Builder::new().prefix("peerferry-").suffix(".pf").tempfile_in(self.root.join("outbox"))?;
        use std::io::Write;
        file.write_all(payload)?;
        file.as_file().sync_all()?;
        // Close the file before the external process opens it (Windows sharing rules).
        let path=file.into_temp_path();
        let mut child=Command::new(&self.config.localsend)
            .args(["--alias",&format!("{}-tx",self.config.alias()),"--port","53318","send","--to",&self.config.target])
            .env("XDG_CONFIG_HOME",self.root.join("tx-config"))
            .arg(&*path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().context("Starting LocalSend sender")?;
        ensure!(wait_bounded(&mut child,Duration::from_secs(40))?,"LocalSend reported failure");
        Ok(())
    }
}

pub fn receiver(config:&Config,root:&Path)->Result<()> {
    let _lock=singleton(root,"receiver")?;
    let status=Command::new(&config.localsend).args(["--alias",&config.alias(),"--port","53317","--destination"])
        .env("XDG_CONFIG_HOME",root.join("rx-config"))
        .arg(root.join("inbox")).status().context("Starting LocalSend receiver")?;
    ensure!(status.success(),"LocalSend receiver exited unsuccessfully");
    Ok(())
}

fn read_packet(path:&Path)->Result<Vec<u8>> {
    let meta=fs::symlink_metadata(path)?;
    ensure!(meta.file_type().is_file() && meta.len()<=MAX_PACKET as u64,"Invalid packet file");
    let mut bytes=Vec::new();
    File::open(path)?.take(MAX_PACKET as u64+1).read_to_end(&mut bytes)?;
    ensure!(bytes.len()<=MAX_PACKET,"Oversized packet");
    Ok(bytes)
}

pub fn scan(store:&mut Store,config:&Config,key:&[u8;32],root:&Path)->Result<usize> {
    let mut count=0;
    let mut paths:Vec<PathBuf>=fs::read_dir(root.join("inbox"))?.filter_map(|e|e.ok().map(|x|x.path())).filter(|p|p.extension().is_some_and(|x|x=="pf")).take(64).collect();
    paths.sort();
    for path in paths.into_iter().take(64) {
        // Invalid or incomplete data is never executed. Give partial writes time to settle;
        // leave transient database errors on disk for retry instead of dropping authenticated data.
        match read_packet(&path).and_then(|b|protocol::open(key,config,&b,protocol::now())) {
            Ok(message)=>{
                match store.ingest(config,&message) {
                    Ok(fresh)=>{ if fresh {count+=1;} fs::remove_file(&path)?; }
                    Err(error)=>{
                        if error.downcast_ref::<rusqlite::Error>().is_none() {
                            eprintln!("Rejected authenticated packet (invalid correlation, duplicate conflict or queue limit).");
                            fs::remove_file(&path)?;
                        }
                        // Database errors leave the file for retry.
                    }
                }
            }
            Err(_)=>{
                let stale=fs::symlink_metadata(&path).ok().and_then(|m|m.modified().ok()).and_then(|t|t.elapsed().ok()).is_some_and(|d|d>Duration::from_secs(60));
                if stale { let _=fs::remove_file(&path); }
            }
        }
    }
    Ok(count)
}

pub fn tick(store:&mut Store,config:&Config,key:&[u8;32],root:&Path,transport:&impl Transport)->Result<bool> {
    scan(store,config,key,root)?;
    store.expire_pending(config)?;
    if let Some(row)=store.next_send()? {
        let payload=protocol::seal(key,&row.message)?;
        let success=transport.send(&payload).is_ok();
        store.sent(&row,success)?;
        Ok(true)
    } else { Ok(false) }
}
