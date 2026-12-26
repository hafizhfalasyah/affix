pub mod agents;

use std::time::Duration;

use laravel::http::client::Client;

/// How long one model may take to answer.
pub const ANSWER_TIMEOUT: Duration = Duration::from_mins(2);

/// The application's HTTP client. An agent's own timeout can only shorten the client's 30 seconds,
/// so calls to Gemini need the longer limit here. Other services keep the default.
pub fn http_client() -> Client {
    Client::new().before_sending(|request| {
        if request.header_value("x-goog-api-key").is_some() {
            request.timeout(ANSWER_TIMEOUT)
        } else {
            request
        }
    })
}
