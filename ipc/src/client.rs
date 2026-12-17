use crate::{DaemonRequest, DaemonStatus, GoXLRCommand, HttpSettings};
use anyhow::Result;
use async_trait::async_trait;

// async_trait's expansion trips this lint on newer clippy; nothing to fix in our code.
#[allow(clippy::double_must_use)]
#[async_trait]
pub trait Client {
    async fn send(&mut self, request: DaemonRequest) -> Result<()>;
    async fn poll_status(&mut self) -> Result<()>;
    async fn command(&mut self, serial: &str, command: GoXLRCommand) -> Result<()>;
    async fn daemon_command(&mut self, command: DaemonRequest) -> Result<()>;
    fn status(&self) -> &DaemonStatus;
    fn http_status(&self) -> &HttpSettings;
}
