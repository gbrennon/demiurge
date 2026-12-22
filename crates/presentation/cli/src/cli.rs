use clap::{Parser, Subcommand};
use ports_inbound::{PlatformReviewPort, ReviewPort, execute_platform_review, execute_review};

use crate::{CliError, PlatformReviewArgs, ReviewArgs};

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
            Command::PlatformReview(_) => unreachable!("platform review is a separate command"),
        }
    }

    pub fn platform_review(&self) -> &PlatformReviewArgs {
        match &self.command {
            Command::Review(_) => unreachable!("review is a separate command"),
            Command::PlatformReview(args) => args,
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

    pub fn run_platform_review<I>(
        args: I,
        port: &dyn PlatformReviewPort,
    ) -> Result<String, CliError>
    where
        I: IntoIterator,
        I::Item: Into<std::ffi::OsString> + Clone,
    {
        let cli = Self::try_parse_from(args).map_err(CliError::arguments)?;
        let review = cli.platform_review();
        execute_platform_review(port, review.repository().to_owned(), review.pull_request())
            .map(|response| format!("{response}\n"))
            .map_err(|error| CliError::application(format!("{error:?}")))
    }
}

#[derive(Debug, Subcommand)]
enum Command {
    Review(ReviewArgs),
    #[command(name = "platform-review")]
    PlatformReview(PlatformReviewArgs),
}
