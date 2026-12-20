pub mod carrier;
pub mod handlers;
pub mod models;
pub mod validation;

use axum::{
    routing::{get, patch, post},
    Router,
};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/organisations/{org_id}/shipments",
            get(handlers::list_shipments).post(handlers::create_shipment),
        )
        .route(
            "/v1/organisations/{org_id}/shipments/{shipment_id}",
            get(handlers::get_shipment),
        )
        .route(
            "/v1/organisations/{org_id}/shipments/{shipment_id}/status",
            post(handlers::update_shipment_status),
        )
        .route(
            "/v1/organisations/{org_id}/shipments/{shipment_id}/items",
            get(handlers::list_items).post(handlers::add_item),
        )
        .route(
            "/v1/organisations/{org_id}/shipments/{shipment_id}/events",
            get(handlers::list_events).post(handlers::add_event),
        )
        .route(
            "/v1/organisations/{org_id}/shipments/{shipment_id}/costs",
            get(handlers::list_costs).post(handlers::add_cost),
        )
        .route(
            "/v1/organisations/{org_id}/shipments/{shipment_id}/exceptions",
            get(handlers::list_exceptions).post(handlers::create_exception),
        )
        .route(
            "/v1/organisations/{org_id}/shipments/{shipment_id}/exceptions/{exc_id}",
            patch(handlers::update_exception),
        )
}
