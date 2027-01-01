use std::io::Read;
use std::time::Duration;
use serde::de::DeserializeOwned;
use ureq::{Agent, AgentBuilder};
use crate::error::{Error, Result};

/// Single place where HTTP happens, so timeouts and the user agent are consistent.
#[derive(Debug, Clone)]
pub struct HttpClient {
    agent: Agent,
    user_agent: String,
}

impl HttpClient {
    pub fn new() -> HttpClient {
        HttpClient::with_user_agent(default_user_agent())
    }

    pub fn with_user_agent(ua: impl Into<String>) -> HttpClient {
        let user_agent = ua.into();
        let agent = AgentBuilder::new()
            .timeout_connect(Duration::from_secs(15))
            .timeout_read(Duration::from_secs(60))
            .user_agent(&user_agent)
            .build();
        HttpClient { agent, user_agent }
    }

    pub fn user_agent(&self) -> &str { &self.user_agent }

    pub fn get_bytes(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>> {
        let resp = self.agent.get(url).call().map_err(|e| transport(url, e))?;
        let mut out = Vec::new();
        resp.into_reader().take(max_bytes).read_to_end(&mut out)?;
        Ok(out)
    }

    pub fn get_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let bytes = self.get_bytes(url, 64 * 1024 * 1024)?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// Streams `url` into `dest` atomically (writes `.part`, then renames).
    /// Returns the number of bytes written and the sha1 of what was written.
    pub fn download_to(&self, url: &str, dest: &std::path::Path) -> Result<(u64, String)> {
        use sha1::{Digest, Sha1};
        if let Some(parent) = dest.parent() { std::fs::create_dir_all(parent)?; }
        let resp = self.agent.get(url).call().map_err(|e| transport(url, e))?;
        let mut reader = resp.into_reader();
        let part = dest.with_extension("part");
        let mut file = std::fs::File::create(&part)?;
        let mut hasher = Sha1::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut total: u64 = 0;
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 { break; }
            std::io::Write::write_all(&mut file, &buf[..n])?;
            hasher.update(&buf[..n]);
            total += n as u64;
        }
        drop(file);
        std::fs::rename(&part, dest)?;
        Ok((total, format!("{:x}", hasher.finalize())))
    }
}

fn default_user_agent() -> String {
    format!(
        "VertexLauncher/{} ({}; {})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

fn transport(url: &str, e: ureq::Error) -> Error {
    match e {
        ureq::Error::Status(code, resp) => Error::Http {
            url: url.to_string(),
            status: Some(code),
            detail: resp.status_text().to_string(),
        },
        ureq::Error::Transport(t) => Error::Http {
            url: url.to_string(),
            status: None,
            detail: t.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_agent_is_identifiable() {
        let c = HttpClient::new();
        assert!(c.user_agent().starts_with("VertexLauncher/"));
    }
}
