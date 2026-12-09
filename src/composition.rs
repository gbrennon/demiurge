use demiurge_application::ReviewService;
use demiurge_infrastructure_git_host::ForgejoGitHost;
use demiurge_infrastructure_llm::OpenAiCompatibleLlm;
use std::env;

pub struct CompositionRoot {
    review_service: ReviewService,
    git_host: ForgejoGitHost,
}

impl CompositionRoot {
    pub fn new(
        llm_endpoint: impl Into<String>,
        llm_model: impl Into<String>,
        git_host_endpoint: impl Into<String>,
        git_host_token: Option<String>,
    ) -> Self {
        Self {
            review_service: ReviewService::new(Box::new(OpenAiCompatibleLlm::new(
                llm_endpoint,
                llm_model,
            ))),
            git_host: ForgejoGitHost::new(git_host_endpoint, git_host_token),
        }
    }

    pub fn from_environment() -> Self {
        Self::new(
            env::var("DEMIURGE_LLM_ENDPOINT")
                .unwrap_or_else(|_| "http://127.0.0.1:8080".to_owned()),
            env::var("DEMIURGE_LLM_MODEL").unwrap_or_else(|_| "default".to_owned()),
            env::var("DEMIURGE_GIT_HOST_ENDPOINT")
                .unwrap_or_else(|_| "https://codeberg.org".to_owned()),
            env::var("DEMIURGE_GIT_HOST_TOKEN").ok(),
        )
    }

    pub fn review_service(&self) -> &ReviewService {
        &self.review_service
    }

    pub fn git_host(&self) -> &ForgejoGitHost {
        &self.git_host
    }
}
