use std::ffi::{OsStr, OsString};
use std::io;
use std::process::{Command, Output};

use ports_outbound::RepositoryError;

pub trait GitTransport {
    fn execute(&self, git_binary: &OsStr, args: &[OsString]) -> io::Result<Output>;
}

#[derive(Debug, Default)]
pub struct SystemGitTransport;

impl GitTransport for SystemGitTransport {
    fn execute(&self, git_binary: &OsStr, args: &[OsString]) -> io::Result<Output> {
        Command::new(git_binary).args(args).output()
    }
}

pub struct GitCommandExecutor {
    git_binary: OsString,
    transport: Box<dyn GitTransport>,
}

impl GitCommandExecutor {
    pub fn new() -> Self {
        Self::with_transport(SystemGitTransport)
    }

    pub fn with_git_binary(binary: impl Into<OsString>) -> Self {
        Self::with_transport_and_binary(SystemGitTransport, binary)
    }

    pub fn with_transport(transport: impl GitTransport + 'static) -> Self {
        Self::with_transport_and_binary(transport, "git")
    }

    pub fn with_transport_and_binary(
        transport: impl GitTransport + 'static,
        binary: impl Into<OsString>,
    ) -> Self {
        Self {
            git_binary: binary.into(),
            transport: Box::new(transport),
        }
    }

    pub fn execute(
        &self,
        args: impl IntoIterator<Item = OsString>,
    ) -> Result<Output, RepositoryError> {
        let args = args.into_iter().collect::<Vec<_>>();
        self.transport
            .execute(&self.git_binary, &args)
            .map_err(|error| RepositoryError::Unavailable(error.to_string()))
    }
}

impl Default for GitCommandExecutor {
    fn default() -> Self {
        Self::new()
    }
}
