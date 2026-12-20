use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrgType {
    Exporter,
    Importer,
    Both,
}

impl OrgType {
    pub fn as_str(self) -> &'static str {
        match self {
            OrgType::Exporter => "EXPORTER",
            OrgType::Importer => "IMPORTER",
            OrgType::Both => "BOTH",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrgRole {
    Owner,
    Admin,
    Member,
    Viewer,
}

impl OrgRole {
    pub fn as_str(self) -> &'static str {
        match self {
            OrgRole::Owner => "OWNER",
            OrgRole::Admin => "ADMIN",
            OrgRole::Member => "MEMBER",
            OrgRole::Viewer => "VIEWER",
        }
    }

    pub fn can_manage_members(self) -> bool {
        matches!(self, OrgRole::Owner | OrgRole::Admin)
    }

    pub fn can_write_domain_data(self) -> bool {
        matches!(self, OrgRole::Owner | OrgRole::Admin | OrgRole::Member)
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct Organisation {
    pub id: Uuid,
    pub name: String,
    pub org_type: String,
    pub country_code: String,
    pub iec_code: Option<String>,
    pub eori_number: Option<String>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrganisationRequest {
    pub name: String,
    pub org_type: OrgType,
    pub country_code: String,
    pub iec_code: Option<String>,
    pub eori_number: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct OrganisationMember {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub user_id: Uuid,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct AddMemberRequest {
    pub user_id: Uuid,
    pub role: OrgRole,
}

pub fn validate_create_org(req: &CreateOrganisationRequest) -> Result<(), AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("organisation name is required".into()));
    }
    let cc = req.country_code.trim();
    if cc.len() != 2 || !cc.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(AppError::BadRequest(
            "country_code must be a 2-letter ISO code".into(),
        ));
    }
    Ok(())
}

async fn list_organisations(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<Organisation>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, Organisation>(
        r#"
        select o.id, o.name, o.org_type, o.country_code, o.iec_code, o.eori_number, o.created_by, o.created_at
        from public.organisations o
        inner join public.organisation_members m on m.organisation_id = o.id
        where m.user_id = $1
        order by o.created_at desc
        "#,
    )
    .bind(user.user_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

async fn create_organisation(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateOrganisationRequest>,
) -> Result<(StatusCode, Json<Organisation>), AppError> {
    validate_create_org(&req)?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let org = sqlx::query_as::<_, Organisation>(
        r#"
        insert into public.organisations (name, org_type, country_code, iec_code, eori_number, created_by)
        values ($1, $2, $3, $4, $5, $6)
        returning id, name, org_type, country_code, iec_code, eori_number, created_by, created_at
        "#,
    )
    .bind(req.name.trim())
    .bind(req.org_type.as_str())
    .bind(req.country_code.trim().to_ascii_uppercase())
    .bind(req.iec_code.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.eori_number.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into public.organisation_members (organisation_id, user_id, role)
        values ($1, $2, 'OWNER')
        "#,
    )
    .bind(org.id)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(org)))
}

async fn list_members(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<OrganisationMember>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let is_member: bool = sqlx::query_scalar(
        "select exists(select 1 from public.organisation_members where organisation_id = $1 and user_id = $2)",
    )
    .bind(org_id)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    if !is_member {
        return Err(AppError::Forbidden("not a member of this organisation".into()));
    }

    let members = sqlx::query_as::<_, OrganisationMember>(
        r#"
        select id, organisation_id, user_id, role, created_at
        from public.organisation_members
        where organisation_id = $1
        order by created_at asc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(members))
}

async fn add_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<AddMemberRequest>,
) -> Result<(StatusCode, Json<OrganisationMember>), AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let caller_role: Option<String> = sqlx::query_scalar(
        "select role from public.organisation_members where organisation_id = $1 and user_id = $2",
    )
    .bind(org_id)
    .bind(user.user_id)
    .fetch_optional(&mut *tx)
    .await?;

    match caller_role.as_deref() {
        Some("OWNER") | Some("ADMIN") => {}
        _ => {
            return Err(AppError::Forbidden(
                "only OWNER or ADMIN can manage organisation members".into(),
            ))
        }
    }

    let member = sqlx::query_as::<_, OrganisationMember>(
        r#"
        insert into public.organisation_members (organisation_id, user_id, role)
        values ($1, $2, $3)
        returning id, organisation_id, user_id, role, created_at
        "#,
    )
    .bind(org_id)
    .bind(req.user_id)
    .bind(req.role.as_str())
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(member)))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/organisations", get(list_organisations).post(create_organisation))
        .route(
            "/api/v1/organisations/{org_id}/members",
            get(list_members).post(add_member),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_permissions_match_spec() {
        assert!(OrgRole::Owner.can_manage_members());
        assert!(OrgRole::Admin.can_manage_members());
        assert!(!OrgRole::Member.can_manage_members());
        assert!(!OrgRole::Viewer.can_manage_members());

        assert!(OrgRole::Member.can_write_domain_data());
        assert!(!OrgRole::Viewer.can_write_domain_data());
    }

    #[test]
    fn validate_create_org_rejects_empty_name_and_bad_country() {
        let bad_name = CreateOrganisationRequest {
            name: "   ".into(),
            org_type: OrgType::Exporter,
            country_code: "IN".into(),
            iec_code: None,
            eori_number: None,
        };
        assert!(validate_create_org(&bad_name).is_err());

        let bad_cc = CreateOrganisationRequest {
            name: "Tiruppur Cottons".into(),
            org_type: OrgType::Exporter,
            country_code: "IND".into(),
            iec_code: None,
            eori_number: None,
        };
        assert!(validate_create_org(&bad_cc).is_err());

        let ok = CreateOrganisationRequest {
            name: "Tiruppur Cottons".into(),
            org_type: OrgType::Exporter,
            country_code: "IN".into(),
            iec_code: Some("0512345678".into()),
            eori_number: None,
        };
        assert!(validate_create_org(&ok).is_ok());
    }
}
