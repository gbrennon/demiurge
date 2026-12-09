use crate::status::TuiStatus;
use demiurge_application::{ReviewPort, ReviewRequest};
use std::cell::RefCell;

pub struct TuiModel {
    repository: String,
    pull_request: u64,
    title: String,
    diff: String,
    status: RefCell<TuiStatus>,
}

impl TuiModel {
    pub fn new(
        repository: impl Into<String>,
        pull_request: u64,
        title: impl Into<String>,
        diff: impl Into<String>,
    ) -> Self {
        Self {
            repository: repository.into(),
            pull_request,
            title: title.into(),
            diff: diff.into(),
            status: RefCell::new(TuiStatus::Idle),
        }
    }

    pub fn pull_request_number(&self) -> u64 {
        self.pull_request
    }

    pub fn status(&self) -> TuiStatus {
        self.status.borrow().clone()
    }

    pub fn submit<P: ReviewPort + ?Sized>(&self, port: &P) {
        *self.status.borrow_mut() = TuiStatus::Submitted;
        let request = ReviewRequest::new(
            self.repository.clone(),
            self.pull_request,
            self.title.clone(),
            self.diff.clone(),
        );
        *self.status.borrow_mut() = match <P as ReviewPort>::execute(port, request) {
            Ok(response) => TuiStatus::Response(response.content().to_owned()),
            Err(error) => TuiStatus::Error(format!("{error:?}")),
        };
    }
}
