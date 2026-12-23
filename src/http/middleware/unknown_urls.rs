use laravel::auth::Auth;
use laravel::http::{IntoResponse, Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

/// Browsers request URLs such as `/.well-known/...` on their own. `Authenticate` would remember
/// one as the page to open after sign-in, so guests are redirected before it runs.
#[middleware]
pub async fn redirect_guests_from_unknown_urls(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if request.expects_json() || auth.check().await? {
        return Ok(next.run(request).await);
    }

    Ok(redirect!(sessions::create).into_response())
}
