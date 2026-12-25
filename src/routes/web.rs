use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{
    ai_request_pastes, ai_request_retries, ai_tests, home, product_archives, product_photos, products, sessions,
    settings,
};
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

        resource!(products).except([Action::Show]);
        route.post("/products/{product}/archive", product_archives::store);
        route.delete("/products/{product}/archive", product_archives::destroy);

        // Eight photos of 10 MB, plus the form around them...
        route
            .post("/products/{product}/photos", product_photos::store)
            .middleware(LimitUploads::megabytes(81));
        route.get("/product-photos/{media_file}", product_photos::show);
        route.delete("/product-photos/{media_file}", product_photos::destroy);

        route.get("/settings", settings::index);
        route.post("/ai-tests", ai_tests::store);
        route.post("/ai-requests/{ai_request}/retry", ai_request_retries::store);
        route.post("/ai-requests/{ai_request}/paste", ai_request_pastes::store);
    });

    route
        .middleware(redirect_guests_from_unknown_urls)
        .middleware(Authenticate)
        .group(|route| {
            route.fallback(async || laravel::abort(404));
        });
}
