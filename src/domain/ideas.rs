//! The only creator of contents. An accepted AI answer becomes ideas, scored with current product data.

use laravel::model::{create, update};

use crate::ai::agents::idea_agent::{self, IdeaOutput};
use crate::domain::idea_score::score;
use crate::models::{Content, ContentStatus, Product};

/// Ideas the owner has not picked. A rejected one can be reopened, so its score stays current too.
const UNPICKED: [ContentStatus; 2] = [ContentStatus::Idea, ContentStatus::Rejected];

/// Store the ideas of one answer. The caller holds the product's lock, so its data cannot change meanwhile.
pub async fn store(product: &Product, prompt: &str, output: IdeaOutput) -> laravel::Result<()> {
    let known = idea_agent::content_ids(prompt);

    for idea in output.ideas {
        let (score, score_breakdown) = score(product, idea.visual_score, idea.visual_reason);

        create!(Content {
            product,
            title: idea.title,
            angle: idea.angle,
            rationale: idea.rationale,
            objective: idea.objective,
            format: idea.format,
            hook_type: idea.hook_type,
            score,
            score_breakdown,
            similar_to_id: idea.similar_to_id.filter(|id| known.contains(id)),
        })
        .await?;
    }

    Ok(())
}

/// Score the unpicked ideas of a product again after its data changed. The AI's part stays.
pub async fn rescore(product: &Product) -> laravel::Result<()> {
    let ideas = product.contents().filter(Content::status.is_in(UNPICKED)).get().await?;

    for idea in ideas {
        let current = idea.score_breakdown;
        let (score, score_breakdown) = score(product, current.visual, current.visual_reason);

        // The owner may pick the idea at this very moment, and a picked one keeps its score...
        update!(Content::query()
            .filter(Content::id.eq(idea.id))
            .filter(Content::status.is_in(UNPICKED)) {
            score,
            score_breakdown,
        })
        .await?;
    }

    Ok(())
}
