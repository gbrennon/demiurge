use clap::{Parser, Subcommand};
use demiurge_application::ReviewPort;

use crate::{CliError, ReviewArgs};

#[derive(Debug, Parser)]
#[command(name = "demiurge", about = "Review a pull request")]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

impl Cli {
    pub fn review(&self) -> &ReviewArgs {
        match &self.command {
            Command::Review(args) => args,
        }
    }

    pub fn run_review<I, P>(args: I, port: &P) -> Result<String, CliError>
    where
        I: IntoIterator,
        I::Item: Into<std::ffi::OsString> + Clone,
        P: ReviewPort + ?Sized,
    {
        let cli = Self::try_parse_from(args).map_err(CliError::arguments)?;
        <P as ReviewPort>::execute(port, cli.review().to_request())
            .map(|response| format!("{}\n", response.content()))
            .map_err(|error| CliError::application(format!("{error:?}")))
    }
}

#[derive(Debug, Subcommand)]
enum Command {
    Review(ReviewArgs),
}
