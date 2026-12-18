use ports_inbound::ReviewApplicationError;
use ports_outbound::ReviewModelPort;
use value_objects::{ReviewModelRequest, STOP_FINISH_REASON};

pub(crate) struct ReviewCompletion {
    model: Box<dyn ReviewModelPort>,
}

impl ReviewCompletion {
    pub(crate) fn new(model: Box<dyn ReviewModelPort>) -> Self {
        Self { model }
    }

    pub(crate) fn complete(&self, prompt: String) -> Result<String, ReviewApplicationError> {
        let completion = self
            .model
            .request_completion(ReviewModelRequest::new(prompt, None))
            .map_err(ReviewApplicationError::ReviewModel)?;

        (completion.finish_reason() == STOP_FINISH_REASON)
            .then_some(())
            .ok_or_else(|| {
                ReviewApplicationError::InvalidCompletion(
                    "Review model completion did not stop normally".to_owned(),
                )
            })?;

        completion.content().map(str::to_owned).ok_or_else(|| {
            ReviewApplicationError::InvalidCompletion(
                "Review model completion did not contain text".to_owned(),
            )
        })
    }
}
