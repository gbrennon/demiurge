use clap::{Parser, Subcommand};
use ports_inbound::{ReviewPort, execute_review};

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

    pub fn run_review<I>(args: I, port: &dyn ReviewPort) -> Result<String, CliError>
    where
        I: IntoIterator,
        I::Item: Into<std::ffi::OsString> + Clone,
    {
        let cli = Self::try_parse_from(args).map_err(CliError::arguments)?;
        let review = cli.review();
        execute_review(
            port,
            review.repository().to_owned(),
            review.pull_request(),
            review.title().to_owned(),
            review.diff().to_owned(),
        )
        .map(|response| format!("{response}\n"))
        .map_err(|error| CliError::application(format!("{error:?}")))
    }
}

#[derive(Debug, Subcommand)]
enum Command {
    Review(ReviewArgs),
}
