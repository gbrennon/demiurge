#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitPullRequest {
    number: u64,
    title: String,
    body: Option<String>,
    html_url: String,
    head_sha: String,
}

impl GitPullRequest {
    pub fn new(
        number: u64,
        title: String,
        body: Option<String>,
        html_url: String,
        head_sha: String,
    ) -> Self {
        Self {
            number,
            title,
            body,
            html_url,
            head_sha,
        }
    }

    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    pub fn html_url(&self) -> &str {
        &self.html_url
    }

    pub fn head_sha(&self) -> &str {
        &self.head_sha
    }
}
