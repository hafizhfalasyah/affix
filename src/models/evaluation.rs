use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Content;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Diagnosis {
    InsufficientData,
    Hook,
    CallToAction,
    Product,
    Healthy,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Repeat,
    Improve,
    Stop,
}

#[model]
pub struct Evaluation {
    pub id: u64,
    pub content_id: u64,
    pub diagnosis: Diagnosis,
    pub verdict: Verdict,
    pub lesson: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub content: BelongsTo<Content>,
}

#[factory(Evaluation)]
pub struct EvaluationFactory;

impl EvaluationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Evaluation> {
        create!(Evaluation {
            content: Content::factory(),
            diagnosis: Diagnosis::Healthy,
            verdict: Verdict::Repeat,
            lesson: fake.sentence(),
        })
    }
}
