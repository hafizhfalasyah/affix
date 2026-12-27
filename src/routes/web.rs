use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{
    ai_request_pastes, ai_request_retries, ai_tests, brief_hooks, brief_requests, briefs, content_rejections,
    content_selections, contents, home, ideas, product_archives, product_photos, products, sessions, settings,
    trend_references,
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

        resource!(trend_references).except([Action::Show]);

        route.get("/ideas", ideas::index);
        route.post("/ideas", ideas::store);
        route.get("/contents/{content}", contents::show);
        route.post("/contents/{content}/selection", content_selections::store);
        route.post("/contents/{content}/rejection", content_rejections::store);
        route.delete("/contents/{content}/rejection", content_rejections::destroy);

        route.post("/contents/{content}/brief-requests", brief_requests::store);
        route.put("/contents/{content}/hook", brief_hooks::update);
        route.get("/contents/{content}/briefs/create", briefs::create);
        route.post("/contents/{content}/briefs", briefs::store);
        route.get("/briefs/{brief}", briefs::show);
        route.get("/briefs/{brief}/edit", briefs::edit);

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
