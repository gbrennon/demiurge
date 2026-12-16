use ports_inbound::{ReviewPort, execute_review};
use std::io::{self, BufRead};

pub struct Daemon<'a> {
    port: &'a dyn ReviewPort,
}

impl<'a> Daemon<'a> {
    pub fn new(port: &'a dyn ReviewPort) -> Self {
        Self { port }
    }

    pub fn run<R, F>(&self, input: R, emit: F) -> io::Result<()>
    where
        R: BufRead,
        F: Fn(String) -> io::Result<()>,
    {
        for line in input.lines() {
            emit(self.process_line(&line?))?;
        }
        Ok(())
    }

    fn process_line(&self, line: &str) -> String {
        match Self::parse_request(line) {
            Ok((repository, pull_request_number, title, diff)) => {
                execute_review(self.port, repository, pull_request_number, title, diff)
                    .map(|response| format!("{response}\n"))
                    .unwrap_or_else(|error| format!("error: {error:?}\n"))
            }
            Err(error) => format!("error: {error}\n"),
        }
    }

    fn parse_request(line: &str) -> Result<(String, u64, String, String), &'static str> {
        let (repository, remainder) = line
            .split_once('\t')
            .ok_or("expected repository, number, title, and diff")?;
        let (number, remainder) = remainder
            .split_once('\t')
            .ok_or("expected repository, number, title, and diff")?;
        let (title, diff) = remainder
            .split_once('\t')
            .ok_or("expected repository, number, title, and diff")?;
        let pull_request_number = number
            .parse::<u64>()
            .map_err(|_| "pull request number must be an integer")?;

        Ok((
            repository.to_owned(),
            pull_request_number,
            title.to_owned(),
            diff.to_owned(),
        ))
    }
}
