use laravel::config::server::Server;
use laravel::config::{self, Env};

#[config::section]
fn server(env: &Env) -> Server {
    Server {
        // `SERVER_HOST` must never expose this private app to the network...
        host: "127.0.0.1".to_owned(),
        ..Server::from_env(env)
    }
}
