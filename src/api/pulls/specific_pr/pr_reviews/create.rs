use crate::models::pulls::ReviewAction;
use crate::pulls::PullRequestHandler;

/// A builder pattern struct for constructing an Octocrab request to create a
/// review under a pull reuqest.
#[derive(serde::Serialize)]
pub struct CreateReviewBuilder<'octo, 'b> {
    #[serde(skip)]
    handler: &'b PullRequestHandler<'octo>,
    #[serde(skip)]
    pr_number: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    commit_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<String>,
    event: ReviewAction,
}

impl<'octo, 'b> CreateReviewBuilder<'octo, 'b> {
    pub fn new(
        handler: &'b PullRequestHandler<'octo>,
        pr_number: u64,
        event: ReviewAction,
    ) -> Self {
        Self {
            handler,
            pr_number,
            commit_id: None,
            body: None,
            event,
        }
    }

    /// The primary body of the review.
    pub fn body<A: Into<String>>(mut self, body: impl Into<Option<A>>) -> Self {
        self.body = body.into().map(A::into);
        self
    }

    /// The commit ID to place the review in. If none is provided, we'll use the latest commit in
    /// the PR.
    pub fn commit_id<A: Into<String>>(mut self, commit_id: impl Into<Option<A>>) -> Self {
        self.commit_id = commit_id.into().map(A::into);
        self
    }

    /// Sends the request to create the review.
    pub async fn send(self) -> crate::Result<crate::models::pulls::Review> {
        let route = format!(
            "/repos/{owner}/{repo}/pulls/{pull_number}/reviews",
            owner = self.handler.owner,
            repo = self.handler.repo,
            pull_number = self.pr_number,
        );

        self.handler.http_post(route, Some(&self)).await
    }
}
