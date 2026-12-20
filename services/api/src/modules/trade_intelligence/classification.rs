use axum::{extract::Query, Json};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ClassificationSearchQuery {
    pub q: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ResearchedClassificationItem {
    pub hs6_candidate: &'static str,
    pub description: &'static str,
    pub itc_hs_status: &'static str,
    pub eu_cn_status: &'static str,
    pub source_note: &'static str,
}

const INITIAL_RESEARCHED_ITEMS: &[ResearchedClassificationItem] = &[
    ResearchedClassificationItem {
        hs6_candidate: "6109.10",
        description: "T-shirts, singlets and other vests, knitted or crocheted, of cotton",
        itc_hs_status: "PENDING_DGFT_VERIFICATION",
        eu_cn_status: "PENDING_TARIC_VERIFICATION",
        source_note: "docs/research/initial-tariff-dataset.md (not an exhaustive database)",
    },
    ResearchedClassificationItem {
        hs6_candidate: "6106.10",
        description: "Women's or girls' blouses, shirts and shirt-blouses, knitted or crocheted, of cotton",
        itc_hs_status: "PENDING_DGFT_VERIFICATION",
        eu_cn_status: "PENDING_TARIC_VERIFICATION",
        source_note: "docs/research/initial-tariff-dataset.md",
    },
    ResearchedClassificationItem {
        hs6_candidate: "6203.42",
        description: "Men's or boys' trousers, bib and brace overalls, breeches and shorts, woven, of cotton",
        itc_hs_status: "PENDING_DGFT_VERIFICATION",
        eu_cn_status: "PENDING_TARIC_VERIFICATION",
        source_note: "docs/research/initial-tariff-dataset.md",
    },
    ResearchedClassificationItem {
        hs6_candidate: "6204.62",
        description: "Women's or girls' trousers, bib and brace overalls, breeches and shorts, woven, of cotton",
        itc_hs_status: "PENDING_DGFT_VERIFICATION",
        eu_cn_status: "PENDING_TARIC_VERIFICATION",
        source_note: "docs/research/initial-tariff-dataset.md",
    },
    ResearchedClassificationItem {
        hs6_candidate: "6205.20",
        description: "Men's or boys' shirts, woven, of cotton",
        itc_hs_status: "PENDING_DGFT_VERIFICATION",
        eu_cn_status: "PENDING_TARIC_VERIFICATION",
        source_note: "docs/research/initial-tariff-dataset.md",
    },
    ResearchedClassificationItem {
        hs6_candidate: "6302.21",
        description: "Bed linen, printed, of cotton",
        itc_hs_status: "PENDING_DGFT_VERIFICATION",
        eu_cn_status: "PENDING_TARIC_VERIFICATION",
        source_note: "docs/research/initial-tariff-dataset.md",
    },
    ResearchedClassificationItem {
        hs6_candidate: "6302.60",
        description: "Toilet linen and kitchen linen, of terry towelling or similar terry fabrics, of cotton",
        itc_hs_status: "PENDING_DGFT_VERIFICATION",
        eu_cn_status: "PENDING_TARIC_VERIFICATION",
        source_note: "docs/research/initial-tariff-dataset.md",
    },
    ResearchedClassificationItem {
        hs6_candidate: "6304.92",
        description: "Other furnishing articles, not knitted or crocheted, of cotton",
        itc_hs_status: "PENDING_DGFT_VERIFICATION",
        eu_cn_status: "PENDING_TARIC_VERIFICATION",
        source_note: "docs/research/initial-tariff-dataset.md",
    },
];

pub async fn search_classifications(
    Query(query): Query<ClassificationSearchQuery>,
) -> Json<Vec<&'static ResearchedClassificationItem>> {
    let q = query.q.unwrap_or_default().trim().to_ascii_lowercase();
    let results: Vec<&'static ResearchedClassificationItem> = INITIAL_RESEARCHED_ITEMS
        .iter()
        .filter(|item| {
            q.is_empty()
                || item.hs6_candidate.to_ascii_lowercase().contains(&q)
                || item.description.to_ascii_lowercase().contains(&q)
        })
        .collect();
    Json(results)
}
