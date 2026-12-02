use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::actions::workspaces::resolve_workspace_context;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let session = request.session().ok();
        let workspace = match &user {
            Some(u) => resolve_workspace_context(u, session).await?,
            None => None,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => props! {
                user => user,
                workspace => workspace,
            },
            status => session.and_then(|s| s.get::<String>("status")),
            error => session.and_then(|s| s.get::<String>("error")),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
