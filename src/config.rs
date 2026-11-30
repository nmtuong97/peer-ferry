use anyhow::{bail, ensure, Context, Result};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub node: String,
    pub peer: String,
    pub target: String,
    pub localsend: PathBuf,
    pub codex: PathBuf,
}

pub fn default_home() -> Result<PathBuf> {
    Ok(dirs::data_local_dir().context("No local data directory; use --home")?.join("peerferry"))
}

pub fn valid_node(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl Config {
    pub fn validate(&self) -> Result<()> {
        ensure!(valid_node(&self.node) && valid_node(&self.peer) && self.node != self.peer, "Invalid or identical node IDs");
        ensure!(!self.target.is_empty() && self.target.len() <= 128 && !self.target.starts_with('-') && !self.target.chars().any(char::is_control), "Invalid LocalSend destination");
        for bin in [&self.localsend, &self.codex] {
            ensure!(!bin.as_os_str().is_empty(), "Empty executable");
            #[cfg(windows)]
            ensure!(bin.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")), "Windows requires a native .exe executable; not .cmd/.bat");
            if bin.components().count() > 1 {
                ensure!(bin.is_absolute(), "Executable paths must be absolute or a PATH command");
            }
        }
        Ok(())
    }

    pub fn alias(&self) -> String { format!("PeerFerry-{}", self.node) }

    pub fn load(root: &Path) -> Result<Self> {
        let c: Self = serde_json::from_slice(&fs::read(root.join("config.json")).context("Run peerferry init first")?)?;
        c.validate()?;
        Ok(c)
    }
}

pub fn ensure_dirs(root: &Path) -> Result<()> {
    fs::create_dir_all(root)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(root, fs::Permissions::from_mode(0o700))?;
    }
    for dir in ["inbox", "outbox", "runtime", "rx-config", "tx-config"] {
        fs::create_dir_all(root.join(dir))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(root.join(dir), fs::Permissions::from_mode(0o700))?;
        }
    }
    Ok(())
}

pub fn parse_key(s: &str) -> Result<[u8; 32]> {
    let bytes = hex::decode(s.trim()).context("Expected a 64-character hexadecimal secret")?;
    bytes.try_into().map_err(|_| anyhow::anyhow!("Expected a 32-byte secret"))
}

pub fn new_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    key
}

fn private_create(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

pub fn init(root: &Path, config: &Config, key: &[u8; 32]) -> Result<()> {
    config.validate()?;
    ensure!(!root.join("config.json").exists() && !root.join("key.hex").exists(), "Already configured or partial initialization; inspect data directory");
    ensure_dirs(root)?;
    private_create(&root.join("key.hex"), hex::encode(key).as_bytes())?;
    if let Err(error) = private_create(&root.join("config.json"), &serde_json::to_vec_pretty(config)?) {
        let _ = fs::remove_file(root.join("key.hex"));
        return Err(error);
    }
    Ok(())
}

pub fn load_key(root: &Path) -> Result<[u8; 32]> {
    parse_key(&fs::read_to_string(root.join("key.hex")).context("Missing pairing key")?)
}

pub fn singleton(root: &Path, name: &str) -> Result<File> {
    let file = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(root.join(format!("{name}.lock")))?;
    if fs2::FileExt::try_lock_exclusive(&file).is_err() {
        bail!("Another {name} process is running for this data directory");
    }
    Ok(file)
}
