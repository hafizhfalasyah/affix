use laravel::db::{self, col};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::domain::brief::{BriefPayload, problems_for};
use crate::domain::content_status::{TransitionError, required_checks, ticked_checks};
use crate::models::{
    AppSettings, Brief, Content, ContentStatus, ContentStatusLog, Cost, CostKind, Diagnosis, Evaluation,
    MaterialSource, MediaFile, MediaKind, MetricSnapshot, Mode, Product, Verdict,
};

const DAYS_BEFORE_EVALUATION: i32 = 7;

/// What the owner does to a content, with the input it needs.
#[derive(Debug)]
pub enum Action {
    Select {
        mode: Mode,
    },
    Reject {
        reason: String,
    },
    Reopen,
    ConfirmBrief,
    StartProduction {
        estimated_cost_idr: Option<i64>,
    },
    ChangeMode {
        mode: Mode,
    },
    SubmitForReview,
    Revise {
        note: String,
    },
    Schedule {
        planned_at: Timestamp,
    },
    CancelSchedule {
        reason: String,
    },
    Publish {
        tiktok_url: String,
        published_at: Timestamp,
    },
    Evaluate {
        diagnosis: Diagnosis,
        verdict: Verdict,
        lesson: String,
    },
    Archive {
        reason: String,
    },
}

/// An action's name, for listing actions before their input exists.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Select,
    Reject,
    Reopen,
    ConfirmBrief,
    StartProduction,
    ChangeMode,
    SubmitForReview,
    Revise,
    Schedule,
    CancelSchedule,
    Publish,
    Evaluate,
    Archive,
}

impl Action {
    fn kind(&self) -> ActionKind {
        match self {
            Self::Select { .. } => ActionKind::Select,
            Self::Reject { .. } => ActionKind::Reject,
            Self::Reopen => ActionKind::Reopen,
            Self::ConfirmBrief => ActionKind::ConfirmBrief,
            Self::StartProduction { .. } => ActionKind::StartProduction,
            Self::ChangeMode { .. } => ActionKind::ChangeMode,
            Self::SubmitForReview => ActionKind::SubmitForReview,
            Self::Revise { .. } => ActionKind::Revise,
            Self::Schedule { .. } => ActionKind::Schedule,
            Self::CancelSchedule { .. } => ActionKind::CancelSchedule,
            Self::Publish { .. } => ActionKind::Publish,
            Self::Evaluate { .. } => ActionKind::Evaluate,
            Self::Archive { .. } => ActionKind::Archive,
        }
    }
}

impl ActionKind {
    /// The transition table. `None` is refused.
    fn target(self, from: ContentStatus) -> Option<ContentStatus> {
        use ContentStatus::*;

        match (self, from) {
            (Self::Select, Idea) => Some(Selected),
            (Self::Reject, Idea) => Some(Rejected),
            (Self::Reopen, Rejected) => Some(Idea),
            (Self::ConfirmBrief, Selected) => Some(Briefed),
            (Self::StartProduction, Briefed) => Some(Producing),
            (Self::ChangeMode, Selected | Briefed | Producing) => Some(Selected),
            (Self::SubmitForReview, Producing) => Some(Review),
            (Self::Revise, Review) => Some(Producing),
            (Self::Schedule, Review) => Some(Scheduled),
            (Self::CancelSchedule, Scheduled) => Some(Review),
            (Self::Publish, Scheduled) => Some(Published),
            (Self::Evaluate, Published) => Some(Evaluated),
            (Self::Archive, Selected | Briefed | Producing | Review) => Some(Archived),
            _ => None,
        }
    }
}

/// An action the content's status allows. A locked one says what is still missing.
#[derive(Debug, PartialEq, Serialize)]
pub struct AvailableAction {
    pub action: ActionKind,
    pub locked_reason: Option<String>,
}

pub async fn available_actions(content: &Content) -> laravel::Result<Vec<AvailableAction>> {
    let mut actions = Vec::new();

    for action in ActionKind::VARIANTS {
        if action.target(content.status).is_none() {
            continue;
        }

        actions.push(AvailableAction {
            action: *action,
            locked_reason: refusal(check_state(*action, content).await)?,
        });
    }

    Ok(actions)
}

/// Why a mode cannot be chosen now, or `None` when it can.
pub async fn mode_lock(mode: Mode) -> laravel::Result<Option<String>> {
    refusal(check_mode(mode).await)
}

fn refusal(result: laravel::Result<()>) -> laravel::Result<Option<String>> {
    match result {
        Ok(()) => Ok(None),
        Err(error) => match error.downcast_ref::<TransitionError>() {
            Some(refusal) => Ok(Some(refusal.to_string())),
            None => Err(error),
        },
    }
}

/// Apply one row of the transition table and log it, or change nothing.
pub async fn transition(content_id: u64, action: Action) -> laravel::Result<Content> {
    db::transaction(async |_| {
        let mut content = Content::find_locked(content_id).await?;
        let from = content.status;
        let kind = action.kind();
        let to = kind
            .target(from)
            .ok_or(TransitionError::NotAllowed { from, action: kind })?;

        check_state(kind, &content).await?;

        let note = apply(action, to, &mut content).await?;

        create!(ContentStatusLog {
            content_id,
            from_status: from,
            to_status: to,
            mode: content.mode,
            note,
        })
        .await?;

        Ok(content)
    })
    .await
}

/// Check the requirements that need no input, so screens can show them before the owner acts.
async fn check_state(action: ActionKind, content: &Content) -> laravel::Result<()> {
    match action {
        ActionKind::Select => {
            if product(content).await?.archived_at.is_some() {
                return Err(TransitionError::ProductArchived.into());
            }
        }
        ActionKind::ConfirmBrief => {
            let mode = content.mode.ok_or(TransitionError::BriefMissing)?;
            let brief = content
                .briefs()
                .filter(Brief::is_active.eq(true))
                .filter(Brief::mode.eq(mode))
                .first()
                .await?
                .ok_or(TransitionError::BriefMissing)?;
            let payload: BriefPayload =
                serde_json::from_value(brief.payload).map_err(|_| TransitionError::BriefInvalid)?;

            if !problems_for(content, &payload).await?.is_empty() {
                return Err(TransitionError::BriefInvalid.into());
            }
        }
        ActionKind::StartProduction => {
            if content.mode == Some(Mode::Ai) {
                enabled_ai_settings().await?;
            } else if product(content).await?.material_source == MaterialSource::None {
                return Err(TransitionError::MaterialMissing.into());
            }
        }
        ActionKind::ChangeMode => {
            // AI is the only other mode a manual content can change to.
            if content.mode != Some(Mode::Ai) {
                enabled_ai_settings().await?;
            }
        }
        ActionKind::SubmitForReview => {
            let has_video = MediaFile::query()
                .filter(MediaFile::content_id.eq(content.id))
                .filter(MediaFile::kind.eq(MediaKind::FinalVideo))
                .filter(MediaFile::is_current.eq(true))
                .exists()
                .await?;

            if !has_video {
                return Err(TransitionError::FinalVideoMissing.into());
            }
        }
        ActionKind::Schedule => {
            let ticked = ticked_checks(content.id).await?;
            let missing: Vec<_> = required_checks(content.uses_ai_media)
                .filter(|check| !ticked.iter().any(|key| key == check.key))
                .map(|check| check.text)
                .collect();

            if !missing.is_empty() {
                return Err(TransitionError::ChecksMissing(missing).into());
            }
        }
        ActionKind::Evaluate => {
            let latest = laravel::now().timestamp().minus(DAYS_BEFORE_EVALUATION.days());

            if content.published_at.is_none_or(|published_at| published_at > latest) {
                return Err(TransitionError::TooEarly.into());
            }

            let has_metrics = MetricSnapshot::query()
                .filter(MetricSnapshot::content_id.eq(content.id))
                .exists()
                .await?;

            if !has_metrics {
                return Err(TransitionError::MetricsMissing.into());
            }
        }
        ActionKind::Reject
        | ActionKind::Reopen
        | ActionKind::Revise
        | ActionKind::CancelSchedule
        | ActionKind::Publish
        | ActionKind::Archive => {}
    }

    Ok(())
}

/// Check the action's input, save the new status with its effects, and return the note to log.
async fn apply(action: Action, to: ContentStatus, content: &mut Content) -> laravel::Result<Option<String>> {
    let content_id = content.id;
    let current_mode = content.mode;
    let created_at = content.created_at;
    let mut changes = content.update().status(to);
    let mut note = None;

    match action {
        Action::Select { mode } => {
            check_mode(mode).await?;
            changes = changes.mode(mode);
        }
        Action::Reject { reason } | Action::Archive { reason } => {
            note = Some(filled(&reason, TransitionError::ReasonMissing)?);
        }
        Action::Reopen | Action::ConfirmBrief | Action::SubmitForReview => {}
        Action::StartProduction { estimated_cost_idr } => {
            if current_mode == Some(Mode::Ai) {
                check_budget(estimated_cost_idr).await?;
            }
        }
        Action::ChangeMode { mode } => {
            if current_mode == Some(mode) {
                return Err(TransitionError::SameMode.into());
            }

            update!(Brief::query().filter(Brief::content_id.eq(content_id)).filter(Brief::is_active.eq(true)) {
                is_active: false,
            })
            .await?;

            changes = changes.mode(mode);
        }
        Action::Revise { note: revision } => {
            note = Some(filled(&revision, TransitionError::RevisionNoteMissing)?);

            db::table("content_checks")
                .filter(col("content_id").eq(content_id))
                .delete()
                .await?;
        }
        Action::Schedule { planned_at } => {
            if !planned_at.is_future() {
                return Err(TransitionError::PlannedAtNotFuture.into());
            }

            changes = changes.planned_at(planned_at);
        }
        Action::CancelSchedule { reason } => {
            note = Some(filled(&reason, TransitionError::ReasonMissing)?);
            changes = changes.planned_at(None::<Timestamp>);
        }
        Action::Publish {
            tiktok_url,
            published_at,
        } => {
            let (url, video_id) = parse_video_link(&tiktok_url).ok_or(TransitionError::InvalidLink)?;

            if published_at.is_future() {
                return Err(TransitionError::PublishedAtInFuture.into());
            }

            if published_at < created_at {
                return Err(TransitionError::PublishedAtBeforeContent.into());
            }

            changes = changes
                .tiktok_url(url)
                .tiktok_video_id(video_id)
                .published_at(published_at);
        }
        Action::Evaluate {
            diagnosis,
            verdict,
            lesson,
        } => {
            let lesson = filled(&lesson, TransitionError::LessonMissing)?;

            create!(Evaluation {
                content_id,
                diagnosis,
                verdict,
                lesson
            })
            .await?;
        }
    }

    // The link columns are the only unique ones, and checking them beforehand would still race.
    changes.await.map_err(|error| {
        if db::is_unique_violation(&error) {
            TransitionError::LinkUsed.into()
        } else {
            error
        }
    })?;

    Ok(note)
}

async fn product(content: &Content) -> laravel::Result<Product> {
    Product::find_or_fail(content.product_id).await
}

async fn check_mode(mode: Mode) -> laravel::Result<()> {
    if mode == Mode::Ai {
        enabled_ai_settings().await?;
    }

    Ok(())
}

async fn enabled_ai_settings() -> laravel::Result<AppSettings> {
    let settings = AppSettings::query().first_or_fail().await?;

    if !settings.ai_video_enabled {
        return Err(TransitionError::AiDisabled.into());
    }

    Ok(settings)
}

/// The month and its spending follow WIB, like every date the owner sees.
async fn check_budget(estimated_cost_idr: Option<i64>) -> laravel::Result<()> {
    let settings = enabled_ai_settings().await?;
    let estimate = estimated_cost_idr
        .filter(|estimate| *estimate >= 0)
        .ok_or(TransitionError::EstimateMissing)?;
    let today = laravel::now().in_tz("Asia/Jakarta")?.date();
    let spent = Cost::query()
        .filter(Cost::kind.is_in([CostKind::AiVideo, CostKind::AiText]))
        .filter(Cost::incurred_on.between(today.first_of_month(), today.last_of_month()))
        .sum(Cost::amount_idr)
        .await?
        .unwrap_or(0);

    if estimate > settings.ai_monthly_budget_idr - spent {
        return Err(TransitionError::OverBudget.into());
    }

    Ok(())
}

fn filled(text: &str, missing: TransitionError) -> Result<String, TransitionError> {
    let text = text.trim();

    if text.is_empty() {
        Err(missing)
    } else {
        Ok(text.to_owned())
    }
}

/// Split `https://www.tiktok.com/@name/video/123` into a clean URL and the video ID.
fn parse_video_link(link: &str) -> Option<(String, String)> {
    let link = link.trim();
    let link = link.split_once(['?', '#']).map_or(link, |(link, _)| link);
    let (name, video_id) = link.strip_prefix("https://www.tiktok.com/@")?.split_once("/video/")?;
    let is_name = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    let is_video_id = !video_id.is_empty() && video_id.chars().all(|c| c.is_ascii_digit());

    (is_name && is_video_id).then(|| (link.to_owned(), video_id.to_owned()))
}
