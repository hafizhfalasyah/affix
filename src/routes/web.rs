use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{LimitUploads, Timeout};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{
    ai_request_pastes, ai_request_retries, ai_tests, brief_hooks, brief_requests, briefs, calendar, content_archives,
    content_checks, content_modes, content_productions, content_publications, content_rejections, content_reviews,
    content_revisions, content_schedule_cancellations, content_schedules, content_selections, contents, final_videos,
    home, ideas, product_archives, product_photos, products, sessions, settings, telegram_chat_searches,
    telegram_chats, telegram_deliveries, telegram_tests, trend_references,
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
        route.get("/contents", contents::index);
        route.get("/contents/{content}", contents::show);
        route.post("/contents/{content}/selection", content_selections::store);
        route.post("/contents/{content}/rejection", content_rejections::store);
        route.delete("/contents/{content}/rejection", content_rejections::destroy);

        route.put("/contents/{content}/mode", content_modes::update);
        route.post("/contents/{content}/production", content_productions::store);
        route.post("/contents/{content}/review", content_reviews::store);
        route.put("/contents/{content}/checks", content_checks::update);
        route.post("/contents/{content}/revisions", content_revisions::store);
        route.post("/contents/{content}/schedule", content_schedules::store);
        // By POST, because a DELETE would carry the reason in the URL...
        route.post(
            "/contents/{content}/schedule-cancellations",
            content_schedule_cancellations::store,
        );
        route.post("/contents/{content}/publication", content_publications::store);
        route.post("/contents/{content}/archive", content_archives::store);

        // One video of 500 MB, plus the form around it...
        route
            .post("/contents/{content}/final-videos", final_videos::store)
            .middleware(LimitUploads::megabytes(501))
            .middleware(Timeout::after(10.minutes()));
        route.get("/final-videos/{media_file}", final_videos::show);
        route.get("/calendar", calendar::index);

        route.post("/contents/{content}/brief-requests", brief_requests::store);
        route.put("/contents/{content}/hook", brief_hooks::update);
        route.get("/contents/{content}/briefs/create", briefs::create);
        route.post("/contents/{content}/briefs", briefs::store);
        route.get("/briefs/{brief}", briefs::show);
        route.get("/briefs/{brief}/edit", briefs::edit);
        route.post("/briefs/{brief}/telegram-deliveries", telegram_deliveries::store);

        route.get("/settings", settings::index);
        // Telegram may take the HTTP client's 30 seconds to answer...
        route
            .post("/telegram-chat-searches", telegram_chat_searches::store)
            .middleware(Timeout::after(40.seconds()));
        route.put("/telegram-chat", telegram_chats::update);
        route
            .post("/telegram-tests", telegram_tests::store)
            .middleware(Timeout::after(40.seconds()));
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
