pub mod models;
pub mod projects;
pub mod purchase_orders;
pub mod quotations;
pub mod rfqs;
pub mod validation;

use axum::{
    extract::{Path, State},
    routing::{get, patch, post},
    Router,
};
use uuid::Uuid;

use crate::{auth::AuthUser, AppState};

use self::models::PoStatus;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/organisations/{org_id}/trade-projects",
            get(projects::list_projects).post(projects::create_project),
        )
        .route(
            "/v1/organisations/{org_id}/trade-projects/{project_id}",
            get(projects::get_project),
        )
        .route(
            "/v1/organisations/{org_id}/trade-projects/{project_id}/status",
            patch(projects::update_project_status),
        )
        .route(
            "/v1/organisations/{org_id}/trade-projects/{project_id}/products",
            get(projects::list_project_products).post(projects::add_project_product),
        )
        .route(
            "/v1/organisations/{org_id}/trade-projects/{project_id}/suppliers",
            get(projects::list_suppliers).post(projects::invite_supplier),
        )
        .route(
            "/v1/organisations/{org_id}/supplier-invitations/{inv_id}/accept",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    projects::respond_invitation(s, u, p, true).await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/supplier-invitations/{inv_id}/decline",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    projects::respond_invitation(s, u, p, false).await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/trade-projects/{project_id}/rfqs",
            get(rfqs::list_rfqs).post(rfqs::create_rfq),
        )
        .route(
            "/v1/organisations/{org_id}/rfqs/{rfq_id}/send",
            post(rfqs::send_rfq),
        )
        .route(
            "/v1/organisations/{org_id}/rfqs/{rfq_id}/quotations",
            post(quotations::create_quotation),
        )
        .route(
            "/v1/organisations/{org_id}/quotations/{quotation_id}/submit",
            post(quotations::submit_quotation),
        )
        .route(
            "/v1/organisations/{org_id}/quotations/{quotation_id}/accept",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    quotations::accept_or_reject_quotation(s, u, p, true).await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/quotations/{quotation_id}/reject",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    quotations::accept_or_reject_quotation(s, u, p, false).await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/trade-projects/{project_id}/quotation-comparison",
            get(quotations::compare_quotations),
        )
        .route(
            "/v1/organisations/{org_id}/trade-projects/{project_id}/purchase-orders",
            get(purchase_orders::list_purchase_orders).post(purchase_orders::create_purchase_order),
        )
        .route(
            "/v1/organisations/{org_id}/purchase-orders/{po_id}/issue",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    purchase_orders::transition_purchase_order(s, u, p, PoStatus::Issued, false)
                        .await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/purchase-orders/{po_id}/acknowledge",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    purchase_orders::transition_purchase_order(
                        s,
                        u,
                        p,
                        PoStatus::Acknowledged,
                        true,
                    )
                    .await
                },
            ),
        )
}
