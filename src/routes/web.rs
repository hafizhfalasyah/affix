use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{home, sessions};
use crate::http::middleware::redirect_guests_from_unknown_urls;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/sign-in", sessions::create);
        route.post("/sign-in", sessions::store);
    });

    // Every other route, including unknown URLs, belongs to the owner...
    route.middleware(Authenticate).group(|route| {
        route.get("/", home::index);
        route.post("/sign-out", sessions::destroy);
    });

    route
        .middleware(redirect_guests_from_unknown_urls)
        .middleware(Authenticate)
        .group(|route| {
            route.fallback(async || laravel::abort(404));
        });
}
