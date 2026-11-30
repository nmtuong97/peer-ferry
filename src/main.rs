#![forbid(unsafe_code)]
use anyhow::{ensure, Context, Result};
use clap::{Parser, Subcommand};
use peerferry::{
    config::{self, Config},
    mcp,
    protocol::Kind,
    store::Store,
    transport::{self, LocalSend},
    worker::{self,Codex},
};
use serde_json::{json,Value};
use std::{
    fs, io::{self, IsTerminal},
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::Duration,
};
use uuid::Uuid;

#[derive(Parser)]
#[command(version, about="Local-first MCP messaging between trusted devices")]
struct Cli {
    /// Dedicated local data directory (defaults to the platform local-data directory).
    #[arg(long,global=true,env="PEERFERRY_HOME")]
    home:Option<PathBuf>,
    #[command(subcommand)]
    command:Action,
}
#[derive(Subcommand)]
enum Action {
    /// Generate a shared pairing secret. Share privately, never commit.
    Secret,
    /// Configure a node; paste the shared secret at the hidden prompt.
    Init {
        #[arg(long)] node:String,
        #[arg(long)] peer:String,
        /// Unique LocalSend receiver alias or local IP; defaults to PeerFerry-<peer>.
        #[arg(long)] target:Option<String>,
        #[arg(long)] localsend:Option<PathBuf>,
        #[arg(long)] codex:Option<PathBuf>,
    },
    /// Inspect configuration and dependencies without revealing the key.
    Doctor,
    /// Start the interactive LocalSend receiver in a dedicated terminal.
    Receiver,
    /// Run durable messaging service (foreground).
    Daemon {
        /// Process one iteration and exit (for diagnostics).
        #[arg(long)] once:bool,
    },
    /// Register the MCP server using Codex CLI.
    Register,
    /// Run MCP STDIO; stdout is reserved for JSON-RPC.
    Mcp,
    /// Queue a message.
    Send { text:String },
    /// Queue a read-only task for local approval by the peer.
    Delegate { text:String },
    /// Get a record and its correlated result.
    Get { id:Uuid },
    /// List messages, pending tasks and results.
    List { #[arg(long,default_value_t=10)] limit:usize },
    /// Explicitly approve and run one pending inbound task in an empty workspace.
    RunTask {
        id:Uuid,
        #[arg(long)] workspace:PathBuf,
        #[arg(long,default_value_t=180)] timeout_secs:u64,
        /// Confirm the displayed task is authorized without another prompt (local operator only).
        #[arg(long)] approve:bool,
    },
    /// Opt in locally to a bounded batch of automatic read-only tasks.
    Worker {
        #[arg(long)] workspace:PathBuf,
        #[arg(long,default_value_t=1)] max_tasks:usize,
        #[arg(long,default_value_t=120)] idle_timeout_secs:u64,
        #[arg(long,default_value_t=180)] timeout_secs:u64,
        /// Explicit local consent to run tasks from the configured peer.
        #[arg(long)] enable_remote_execution:bool,
    },
    /// Mark interrupted tasks unknown, without rerunning them.
    Recover,
}

fn native_bin(name:&str)->PathBuf {
    if cfg!(windows) {PathBuf::from(format!("{name}.exe"))} else {PathBuf::from(name)}
}
fn print(value:Value)->Result<()> {
    println!("{}",serde_json::to_string_pretty(&value)?);
    Ok(())
}
fn check_bin(path:&PathBuf)->bool {
    Command::new(path).arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
        .and_then(|mut child|transport::wait_bounded(&mut child,Duration::from_secs(10)).map_err(io::Error::other)).unwrap_or(false)
}

fn main()->Result<()> {
    let cli=Cli::parse();
    if matches!(&cli.command,Action::Secret) {
        println!("{}",hex::encode(config::new_key()));
        return Ok(());
    }
    let home=match cli.home {Some(p)=>p,None=>config::default_home()?};
    let home=if home.is_absolute(){home}else{std::env::current_dir()?.join(home)};
    if let Action::Init {node,peer,target,localsend,codex}=&cli.command {
        let c=Config {
            node:node.clone(),peer:peer.clone(),target:target.clone().unwrap_or_else(||format!("PeerFerry-{peer}")),
            localsend:localsend.clone().unwrap_or_else(||native_bin("localsend-cli")),
            codex:codex.clone().unwrap_or_else(||native_bin("codex")),
        };
        ensure!(io::stdin().is_terminal(),"Initialization requires a private interactive terminal");
        let secret=rpassword::prompt_password("Shared secret (64 hex characters): ")?;
        config::init(&home,&c,&config::parse_key(&secret)?)?;
        return print(json!({"configured":true,"node":c.node,"peer":c.peer,"home":home}));
    }
    let c=Config::load(&home)?;
    config::ensure_dirs(&home)?;
    let home=fs::canonicalize(&home)?;
    let key=config::load_key(&home)?;
    match cli.command {
        Action::Secret | Action::Init{..}=>unreachable!(),
        Action::Doctor=>{
            let local=check_bin(&c.localsend);
            let codex=check_bin(&c.codex);
            print(json!({"node":c.node,"peer":c.peer,"target":c.target,"receiver_alias":c.alias(),"data_directory":home,"localsend_version_check":local,"codex_version_check":codex,"online":"unknown","worker":"local approval or bounded opt-in batch"}))?;
            ensure!(local && codex,"Dependency check failed");
        }
        Action::Register=>{
            let exe=std::env::current_exe()?;
            let status=Command::new(&c.codex).args(["mcp","add","peerferry","--"]).arg(exe).arg("--home").arg(&home).arg("mcp").status().context("Registering MCP")?;
            ensure!(status.success(),"Codex MCP registration failed");
        }
        Action::Receiver=>transport::receiver(&c,&home)?,
        Action::Daemon{once}=>{
            let _lock=config::singleton(&home,"daemon")?;
            let mut store=Store::open(&home)?;
            let transport=LocalSend{config:&c,root:&home};
            eprintln!("PeerFerry daemon: {} -> {}",c.node,c.peer);
            loop {
                match transport::tick(&mut store,&c,&key,&home,&transport) {
                    Ok(_)=>{},
                    Err(error)=>{
                        if once {return Err(error);}
                        eprintln!("Daemon iteration failed; retrying. Check local disk and configuration.");
                    }
                }
                if once {break;}
                thread::sleep(Duration::from_secs(1));
            }
        }
        Action::Mcp=>{
            let store=Store::open(&home)?;
            mcp::serve(&store,&c,io::stdin().lock(),io::stdout().lock())?;
        }
        Action::Send{text}=>print(json!({"id":Store::open(&home)?.enqueue(&c,Kind::Message,text)?,"state":"queued"}))?,
        Action::Delegate{text}=>print(json!({"id":Store::open(&home)?.enqueue(&c,Kind::Task,text)?,"state":"queued"}))?,
        Action::Get{id}=>{
            let store=Store::open(&home)?;
            print(json!({"record":store.get(id)?,"results":store.results(id)?}))?;
        }
        Action::List{limit}=>print(json!({"messages":Store::open(&home)?.list(limit)?}))?,
        Action::Recover=>{
            let mut store=Store::open(&home)?;
            print(json!({"recovered":worker::recover(&mut store,&c,&home)?}))?;
        }
        Action::Worker{workspace,max_tasks,idle_timeout_secs,timeout_secs,enable_remote_execution}=>{
            ensure!(enable_remote_execution,"Automatic execution is off; explicitly pass --enable-remote-execution locally");
            ensure!((1..=10).contains(&max_tasks) && (1..=600).contains(&idle_timeout_secs) && (1..=600).contains(&timeout_secs),"Invalid worker budget");
            worker::validate_workspace(&home,&workspace)?;
            let _batch_lock=config::singleton(&home,"worker-batch")?;
            let mut store=Store::open(&home)?;
            let runtime=Codex{config:&c,root:&home,workspace:&workspace,timeout:Duration::from_secs(timeout_secs)};
            worker::recover(&mut store,&c,&home)?;
            let mut processed=0;
            let mut last_activity=std::time::Instant::now();
            eprintln!("Local opt-in worker active for peer {}; maximum {} tasks.",c.peer,max_tasks);
            while processed<max_tasks && last_activity.elapsed()<Duration::from_secs(idle_timeout_secs) {
                if let Some(id)=store.next_task()? {
                    worker::run_approved(&mut store,&c,&home,id,&runtime)?;
                    processed+=1;
                    last_activity=std::time::Instant::now();
                } else {
                    thread::sleep(Duration::from_secs(1));
                }
            }
            print(json!({"processed":processed,"worker":"stopped"}))?;
        }
        Action::RunTask{id,workspace,timeout_secs,approve}=>{
            ensure!((1..=600).contains(&timeout_secs),"Timeout must be 1–600 seconds");
            worker::validate_workspace(&home,&workspace)?;
            let mut store=Store::open(&home)?;
            let task=store.get(id)?.context("Unknown task ID")?;
            ensure!(task.direction=="in" && task.message.kind==Kind::Task && task.state=="pending","Only pending inbound tasks may be approved");
            // JSON-escape the untrusted text (including control characters).
            eprintln!("Review untrusted task: {}",serde_json::to_string(&task.message.text)?);
            if !approve {
                ensure!(io::stdin().is_terminal(),"Use local interactive approval");
                eprintln!("Run this task with Codex read-only sandbox? Type APPROVE to continue.");
                let mut answer=String::new();
                io::stdin().read_line(&mut answer)?;
                ensure!(answer.trim()=="APPROVE","Task not approved");
            }
            let runtime=Codex{config:&c,root:&home,workspace:&workspace,timeout:Duration::from_secs(timeout_secs)};
            worker::run_approved(&mut store,&c,&home,id,&runtime)?;
            print(json!({"record":store.get(id)?,"results":store.results(id)?}))?;
        }
    }
    Ok(())
}
