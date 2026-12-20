pub mod classification;
pub mod landed_cost;
pub mod models;
pub mod tariff;
pub mod tariff_lookup;
pub mod validation;

use axum::{
    routing::get,
    Router,
};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/trade-intelligence/agreement-status",
            get(tariff_lookup::get_agreement_status),
        )
        .route(
            "/v1/trade-intelligence/tariffs/lookup",
            get(tariff_lookup::lookup_tariff),
        )
        .route(
            "/v1/trade-intelligence/classifications/search",
            get(classification::search_classifications),
        )
        .route(
            "/v1/organisations/{org_id}/landed-cost-calculations",
            get(landed_cost::list_landed_costs).post(landed_cost::create_landed_cost),
        )
        .route(
            "/v1/organisations/{org_id}/landed-cost-calculations/{calc_id}",
            get(landed_cost::get_landed_cost),
        )
}
