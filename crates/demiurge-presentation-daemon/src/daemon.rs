use demiurge_application::{ReviewPort, ReviewRequest};
use std::io::{self, BufRead};

pub struct Daemon<'a> {
    port: &'a dyn ReviewPort,
}

impl<'a> Daemon<'a> {
    pub fn new(port: &'a dyn ReviewPort) -> Self {
        Self { port }
    }

    pub fn run<R: BufRead>(&self, input: R) -> io::Result<String> {
        input
            .lines()
            .map(|line| line.map(|line| self.process_line(&line)))
            .collect::<Result<Vec<_>, _>>()
            .map(|lines| lines.concat())
    }

    fn process_line(&self, line: &str) -> String {
        match Self::parse_request(line) {
            Ok(request) => <dyn ReviewPort>::execute(self.port, request)
                .map(|response| format!("{}\n", response.content()))
                .unwrap_or_else(|error| format!("error: {error:?}\n")),
            Err(error) => format!("error: {error}\n"),
        }
    }

    fn parse_request(line: &str) -> Result<ReviewRequest, &'static str> {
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

        Ok(ReviewRequest::new(
            repository.to_owned(),
            pull_request_number,
            title.to_owned(),
            diff.to_owned(),
        ))
    }
}
