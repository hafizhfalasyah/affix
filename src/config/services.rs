use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Telegram {
    #[env("TELEGRAM_BOT_TOKEN")]
    pub bot_token: Option<String>,
}
