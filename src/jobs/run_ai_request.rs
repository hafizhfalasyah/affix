use std::time::Instant;

use laravel::ai::{
    self, Agent, InsufficientCredits, InvalidOutput, Message, Overloaded, ProviderError, RateLimited, Usage,
};
use laravel::http::client;
use laravel::queue::{Queueable, job};
use serde_json::Value;

use crate::ai::ANSWER_TIMEOUT;
use crate::ai::agents::brief_agent::BriefAgent;
use crate::ai::agents::idea_agent::IdeaAgent;
use crate::domain::ai_requests;
use crate::models::{AiFailure, AiPurpose, AiRequest};

#[derive(Queueable)]
pub struct RunAiRequest {
    pub ai_request_id: u64,
}

// Two calls of at most two minutes each fit inside the job's own limit...
#[job(tries = 1, timeout = 5.minutes())]
impl RunAiRequest {
    pub async fn handle(self) -> laravel::Result<()> {
        // Deleting a product deletes its requests...
        let Some(request) = AiRequest::find(self.ai_request_id).await? else {
            return Ok(());
        };
        let mut failure = AiFailure::MissingKey;

        for model in ai_requests::models().into_iter().flatten() {
            if !ai_requests::mark_sent(request.id, &model).await? {
                return Ok(());
            }

            match ask(&request, &model).await {
                Ok((response, usage)) => {
                    return ai_requests::succeed(
                        &request,
                        response,
                        i32::try_from(usage.input_tokens)?,
                        i32::try_from(usage.output_tokens)?,
                    )
                    .await;
                }
                Err(error) => {
                    failure = AiFailure::from(&error);
                    report(&request, failure);

                    if !is_worth_another_model(&error) {
                        break;
                    }
                }
            }
        }

        ai_requests::fail(request.id, failure).await
    }

    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        ai_requests::fail(self.ai_request_id, AiFailure::Interrupted).await
    }
}

async fn ask(request: &AiRequest, model: &str) -> laravel::Result<(Value, Usage)> {
    match request.purpose {
        AiPurpose::Ideas => {
            let answer = IdeaAgent
                .prompt(&request.prompt)
                .model(model)
                .timeout(ANSWER_TIMEOUT)
                .await?;

            Ok((serde_json::to_value(answer.output)?, answer.usage))
        }
        AiPurpose::Test => {
            let answer = ai::prompt(&request.prompt).model(model).timeout(ANSWER_TIMEOUT).await?;

            Ok((Value::String(answer.output), answer.usage))
        }
        AiPurpose::Brief => Box::pin(ask_for_brief(request, model)).await,
    }
}

/// Ask once more when the brief breaks the rules. Both calls share the time of one, so the job's limit holds.
async fn ask_for_brief(request: &AiRequest, model: &str) -> laravel::Result<(Value, Usage)> {
    let started = Instant::now();
    let first = BriefAgent
        .prompt(&request.prompt)
        .model(model)
        .timeout(ANSWER_TIMEOUT)
        .await?;
    let problems = ai_requests::brief_problems(request, &first.output).await?;

    if problems.is_empty() {
        return Ok((serde_json::to_value(first.output)?, first.usage));
    }

    let list: String = problems
        .iter()
        .map(|problem| format!("- {}: {}\n", problem.field, problem.message))
        .collect();
    let second = BriefAgent
        .prompt(format!(
            "Brief itu melanggar aturan berikut:\n{list}\nPerbaiki, lalu balas lagi dengan seluruh brief."
        ))
        .messages(vec![Message::user(&request.prompt), Message::assistant(first.text)])
        .model(model)
        .max_steps(1)
        .timeout(ANSWER_TIMEOUT.saturating_sub(started.elapsed()))
        .await;

    match second {
        Ok(second) => Ok((serde_json::to_value(second.output)?, first.usage + second.usage)),
        // The first brief still helps the owner more than nothing...
        Err(error) => {
            report(request, AiFailure::from(&error));

            Ok((serde_json::to_value(first.output)?, first.usage))
        }
    }
}

/// Log the category only, because the error itself may quote the prompt or the answer.
fn report(request: &AiRequest, failure: AiFailure) {
    laravel::report(laravel::Error::msg(format!(
        "AI request {} failed: {failure:?}",
        request.id
    )));
}

/// The framework can only switch providers, not models, so the job does it.
fn is_worth_another_model(error: &laravel::Error) -> bool {
    error.is::<RateLimited>()
        || error.is::<InsufficientCredits>()
        || error.is::<Overloaded>()
        || error.downcast_ref().is_some_and(client::Error::is_timeout)
}

impl From<&laravel::Error> for AiFailure {
    fn from(error: &laravel::Error) -> Self {
        if error.is::<RateLimited>() || error.is::<InsufficientCredits>() {
            return Self::Quota;
        }
        if error.is::<Overloaded>() {
            return Self::Overloaded;
        }
        if error.is::<InvalidOutput>() {
            return Self::InvalidOutput;
        }
        if let Some(ProviderError {
            status: Some(status), ..
        }) = error.downcast_ref()
        {
            return if *status >= 500 {
                Self::Overloaded
            } else {
                Self::Rejected
            };
        }

        match error.downcast_ref::<client::Error>() {
            Some(client::Error::Connection(error)) if error.is_timeout() => Self::Timeout,
            Some(client::Error::Connection(_)) => Self::Unreachable,
            _ => Self::Unknown,
        }
    }
}
