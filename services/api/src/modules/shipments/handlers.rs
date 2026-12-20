use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{
    models::{
        ShipmentCostView, ShipmentEventView, ShipmentExceptionView, ShipmentItemView,
        ShipmentStatus, ShipmentView, TransportMode,
    },
    validation::{can_transition_shipment, validate_cost_amount},
};

#[derive(Debug, Deserialize)]
pub struct ListShipmentsQuery {
    pub status: Option<String>,
    pub transport_mode: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateShipmentRequest {
    pub purchase_order_id: Option<Uuid>,
    pub shipment_reference: String,
    pub transport_mode: TransportMode,
    pub origin_country: Option<String>,
    pub origin_location: Option<String>,
    pub destination_country: Option<String>,
    pub destination_location: Option<String>,
    pub carrier_name: Option<String>,
    pub tracking_reference: Option<String>,
    pub bill_of_lading_number: Option<String>,
    pub air_waybill_number: Option<String>,
    pub container_reference: Option<String>,
    pub estimated_departure_at: Option<DateTime<Utc>>,
    pub estimated_arrival_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateShipmentStatusRequest {
    pub shipment_status: ShipmentStatus,
    pub location: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddShipmentItemRequest {
    pub description: String,
    pub quantity_shipped: f64,
    pub unit: Option<String>,
    pub package_count: Option<i32>,
    pub gross_weight: Option<f64>,
    pub net_weight: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct AddShipmentEventRequest {
    pub event_type: String,
    pub event_description: String,
    pub location: Option<String>,
    pub occurred_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct AddShipmentCostRequest {
    pub cost_category: String,
    pub amount: f64,
    pub currency: Option<String>,
    pub description: Option<String>,
    pub is_estimated: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateExceptionRequest {
    pub exception_type: String,
    pub description: String,
    pub severity: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateExceptionRequest {
    pub resolution_status: Option<String>,
    pub resolution_notes: Option<String>,
}

pub async fn list_shipments(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Query(q): Query<ListShipmentsQuery>,
) -> Result<Json<Vec<ShipmentView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let search_pat = q
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let rows = sqlx::query_as::<_, ShipmentView>(
        r#"
        select s.id, s.organisation_id, s.purchase_order_id, s.shipment_reference, s.transport_mode,
               s.shipment_status, s.origin_country, s.origin_location, s.destination_country,
               s.destination_location, s.carrier_name, s.tracking_reference,
               s.bill_of_lading_number, s.air_waybill_number, s.container_reference,
               s.estimated_departure_at, s.estimated_arrival_at, s.actual_arrival_at, s.updated_at
        from public.shipments s
        left join public.trade_orders o on o.id = s.purchase_order_id
        where s.archived_at is null
          and (s.organisation_id = $1 or o.buyer_organisation_id = $1 or o.supplier_organisation_id = $1)
          and ($2::text is null or s.shipment_status = $2)
          and ($3::text is null or s.transport_mode = $3)
          and ($4::text is null or coalesce(s.shipment_reference, '') ilike $4 or coalesce(s.tracking_reference, '') ilike $4)
        order by s.updated_at desc
        "#,
    )
    .bind(org_id)
    .bind(q.status.as_deref().filter(|s| !s.is_empty()))
    .bind(q.transport_mode.as_deref().filter(|s| !s.is_empty()))
    .bind(search_pat)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn create_shipment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateShipmentRequest>,
) -> Result<(StatusCode, Json<ShipmentView>), AppError> {
    if req.shipment_reference.trim().is_empty() {
        return Err(AppError::BadRequest(
            "shipment_reference is required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    if let Some(po_id) = req.purchase_order_id {
        let can_use_po: bool = sqlx::query_scalar(
            "select exists(select 1 from public.trade_orders where id = $1 and (buyer_organisation_id = $2 or supplier_organisation_id = $2))",
        )
        .bind(po_id)
        .bind(org_id)
        .fetch_one(&mut *tx)
        .await?;
        if !can_use_po {
            return Err(AppError::Forbidden(
                "purchase order does not belong to this organisation".into(),
            ));
        }
    }

    let shipment = sqlx::query_as::<_, ShipmentView>(
        r#"
        insert into public.shipments
          (organisation_id, purchase_order_id, shipment_reference, transport_mode, shipment_status,
           origin_country, origin_location, destination_country, destination_location,
           carrier_name, tracking_reference, bill_of_lading_number, air_waybill_number,
           container_reference, estimated_departure_at, estimated_arrival_at, created_by)
        values ($1, $2, $3, $4, 'DRAFT', $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
        returning id, organisation_id, purchase_order_id, shipment_reference, transport_mode,
                  shipment_status, origin_country, origin_location, destination_country,
                  destination_location, carrier_name, tracking_reference,
                  bill_of_lading_number, air_waybill_number, container_reference,
                  estimated_departure_at, estimated_arrival_at, actual_arrival_at, updated_at
        "#,
    )
    .bind(org_id)
    .bind(req.purchase_order_id)
    .bind(req.shipment_reference.trim())
    .bind(req.transport_mode.as_str())
    .bind(
        req.origin_country
            .as_deref()
            .map(|s| s.trim().to_ascii_uppercase()),
    )
    .bind(req.origin_location.as_deref().map(str::trim))
    .bind(
        req.destination_country
            .as_deref()
            .map(|s| s.trim().to_ascii_uppercase()),
    )
    .bind(req.destination_location.as_deref().map(str::trim))
    .bind(req.carrier_name.as_deref().map(str::trim))
    .bind(req.tracking_reference.as_deref().map(str::trim))
    .bind(req.bill_of_lading_number.as_deref().map(str::trim))
    .bind(req.air_waybill_number.as_deref().map(str::trim))
    .bind(req.container_reference.as_deref().map(str::trim))
    .bind(req.estimated_departure_at)
    .bind(req.estimated_arrival_at)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into public.shipment_events
          (organisation_id, shipment_id, event_type, event_status, event_description, recorded_by, source)
        values ($1, $2, 'SHIPMENT_CREATED', 'DRAFT', 'Shipment created', $3, 'SYSTEM_GENERATED')
        "#,
    )
    .bind(org_id)
    .bind(shipment.id)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(shipment)))
}

pub async fn get_shipment(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, shipment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ShipmentView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ShipmentView>(
        r#"
        select s.id, s.organisation_id, s.purchase_order_id, s.shipment_reference, s.transport_mode,
               s.shipment_status, s.origin_country, s.origin_location, s.destination_country,
               s.destination_location, s.carrier_name, s.tracking_reference,
               s.bill_of_lading_number, s.air_waybill_number, s.container_reference,
               s.estimated_departure_at, s.estimated_arrival_at, s.actual_arrival_at, s.updated_at
        from public.shipments s
        left join public.trade_orders o on o.id = s.purchase_order_id
        where s.id = $1 and s.archived_at is null
          and (s.organisation_id = $2 or o.buyer_organisation_id = $2 or o.supplier_organisation_id = $2)
        "#,
    )
    .bind(shipment_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("shipment not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

pub async fn update_shipment_status(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, shipment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateShipmentStatusRequest>,
) -> Result<Json<ShipmentView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let curr_str: Option<String> = sqlx::query_scalar(
        "select shipment_status from public.shipments where id = $1 and organisation_id = $2 for update",
    )
    .bind(shipment_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let curr = curr_str
        .as_deref()
        .and_then(ShipmentStatus::from_db)
        .ok_or_else(|| AppError::NotFound("shipment not found".into()))?;

    if !can_transition_shipment(curr, req.shipment_status) {
        return Err(AppError::BadRequest(format!(
            "cannot transition shipment from {} to {}",
            curr.as_str(),
            req.shipment_status.as_str()
        )));
    }

    let updated = sqlx::query_as::<_, ShipmentView>(
        r#"
        update public.shipments
        set shipment_status = $3,
            actual_arrival_at = case when $3 = 'DELIVERED' then now() else actual_arrival_at end,
            updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, purchase_order_id, shipment_reference, transport_mode,
                  shipment_status, origin_country, origin_location, destination_country,
                  destination_location, carrier_name, tracking_reference,
                  bill_of_lading_number, air_waybill_number, container_reference,
                  estimated_departure_at, estimated_arrival_at, actual_arrival_at, updated_at
        "#,
    )
    .bind(shipment_id)
    .bind(org_id)
    .bind(req.shipment_status.as_str())
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into public.shipment_events
          (organisation_id, shipment_id, event_type, event_status, event_description, location, recorded_by, source)
        values ($1, $2, 'STATUS_UPDATED', $3, $4, $5, $6, 'USER_REPORTED')
        "#,
    )
    .bind(org_id)
    .bind(shipment_id)
    .bind(req.shipment_status.as_str())
    .bind(req.notes.as_deref().unwrap_or("Status updated"))
    .bind(req.location.as_deref().map(str::trim))
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(updated))
}

pub async fn list_events(
    State(state): State<AppState>,
    user: AuthUser,
    Path((_org_id, shipment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ShipmentEventView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ShipmentEventView>(
        r#"
        select id, shipment_id, event_type, event_status, event_description, location, occurred_at, source
        from public.shipment_events
        where shipment_id = $1
        order by occurred_at asc
        "#,
    )
    .bind(shipment_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn add_event(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, shipment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AddShipmentEventRequest>,
) -> Result<(StatusCode, Json<ShipmentEventView>), AppError> {
    if req.event_type.trim().is_empty() || req.event_description.trim().is_empty() {
        return Err(AppError::BadRequest(
            "event_type and event_description are required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    // Users can only record USER_REPORTED events (never impersonate CARRIER_REPORTED).
    let row = sqlx::query_as::<_, ShipmentEventView>(
        r#"
        insert into public.shipment_events
          (organisation_id, shipment_id, event_type, event_description, location, occurred_at, recorded_by, source)
        values ($1, $2, $3, $4, $5, coalesce($6, now()), $7, 'USER_REPORTED')
        returning id, shipment_id, event_type, event_status, event_description, location, occurred_at, source
        "#,
    )
    .bind(org_id)
    .bind(shipment_id)
    .bind(req.event_type.trim())
    .bind(req.event_description.trim())
    .bind(req.location.as_deref().map(str::trim))
    .bind(req.occurred_at)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_items(
    State(state): State<AppState>,
    user: AuthUser,
    Path((_org_id, shipment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ShipmentItemView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ShipmentItemView>(
        r#"
        select id, shipment_id, description, quantity_shipped::float8 as quantity_shipped,
               unit, package_count, gross_weight::float8 as gross_weight, net_weight::float8 as net_weight
        from public.shipment_items
        where shipment_id = $1
        order by created_at asc
        "#,
    )
    .bind(shipment_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn add_item(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, shipment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AddShipmentItemRequest>,
) -> Result<(StatusCode, Json<ShipmentItemView>), AppError> {
    if req.description.trim().is_empty() || req.quantity_shipped <= 0.0 {
        return Err(AppError::BadRequest(
            "description and positive quantity_shipped are required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ShipmentItemView>(
        r#"
        insert into public.shipment_items
          (organisation_id, shipment_id, description, quantity_shipped, unit, package_count, gross_weight, net_weight)
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        returning id, shipment_id, description, quantity_shipped::float8 as quantity_shipped,
                  unit, package_count, gross_weight::float8 as gross_weight, net_weight::float8 as net_weight
        "#,
    )
    .bind(org_id)
    .bind(shipment_id)
    .bind(req.description.trim())
    .bind(req.quantity_shipped)
    .bind(req.unit.as_deref().unwrap_or("PCS"))
    .bind(req.package_count)
    .bind(req.gross_weight)
    .bind(req.net_weight)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_costs(
    State(state): State<AppState>,
    user: AuthUser,
    Path((_org_id, shipment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ShipmentCostView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ShipmentCostView>(
        r#"
        select id, shipment_id, cost_category, amount::float8 as amount, currency,
               description, recorded_date, is_estimated
        from public.shipment_costs
        where shipment_id = $1
        order by recorded_date desc
        "#,
    )
    .bind(shipment_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn add_cost(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, shipment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AddShipmentCostRequest>,
) -> Result<(StatusCode, Json<ShipmentCostView>), AppError> {
    validate_cost_amount(req.amount)?;
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ShipmentCostView>(
        r#"
        insert into public.shipment_costs
          (organisation_id, shipment_id, cost_category, amount, currency, description, is_estimated)
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id, shipment_id, cost_category, amount::float8 as amount, currency,
                  description, recorded_date, is_estimated
        "#,
    )
    .bind(org_id)
    .bind(shipment_id)
    .bind(req.cost_category.trim())
    .bind(req.amount)
    .bind(req.currency.as_deref().unwrap_or("EUR"))
    .bind(req.description.as_deref().map(str::trim))
    .bind(req.is_estimated.unwrap_or(true))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_exceptions(
    State(state): State<AppState>,
    user: AuthUser,
    Path((_org_id, shipment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ShipmentExceptionView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ShipmentExceptionView>(
        r#"
        select id, shipment_id, exception_type, description, severity, resolution_status, resolution_notes, reported_at
        from public.shipment_exceptions
        where shipment_id = $1
        order by reported_at desc
        "#,
    )
    .bind(shipment_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn create_exception(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, shipment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateExceptionRequest>,
) -> Result<(StatusCode, Json<ShipmentExceptionView>), AppError> {
    if req.exception_type.trim().is_empty() || req.description.trim().is_empty() {
        return Err(AppError::BadRequest(
            "exception_type and description are required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ShipmentExceptionView>(
        r#"
        insert into public.shipment_exceptions
          (organisation_id, shipment_id, exception_type, description, severity, reported_by)
        values ($1, $2, $3, $4, $5, $6)
        returning id, shipment_id, exception_type, description, severity, resolution_status, resolution_notes, reported_at
        "#,
    )
    .bind(org_id)
    .bind(shipment_id)
    .bind(req.exception_type.trim())
    .bind(req.description.trim())
    .bind(req.severity.as_deref().unwrap_or("MEDIUM"))
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn update_exception(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, _shipment_id, exc_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<UpdateExceptionRequest>,
) -> Result<Json<ShipmentExceptionView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ShipmentExceptionView>(
        r#"
        update public.shipment_exceptions
        set
          resolution_status = coalesce($3, resolution_status),
          resolution_notes = coalesce($4, resolution_notes),
          resolved_at = case when $3 in ('RESOLVED', 'CLOSED') then now() else resolved_at end
        where id = $1 and organisation_id = $2
        returning id, shipment_id, exception_type, description, severity, resolution_status, resolution_notes, reported_at
        "#,
    )
    .bind(exc_id)
    .bind(org_id)
    .bind(req.resolution_status.as_deref())
    .bind(req.resolution_notes.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("exception not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}
