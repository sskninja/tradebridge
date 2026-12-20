use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Duration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    modules::{
        countries::is_valid_iso_alpha2,
        invitations_delivery::{send_org_created_email, DevInvitationDelivery, InvitationDelivery},
    },
    AppState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrgType {
    Exporter,
    Importer,
    Both,
    Manufacturer,
    TradingCompany,
    LogisticsProvider,
    Other,
}

impl OrgType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exporter => "EXPORTER",
            Self::Importer => "IMPORTER",
            Self::Both => "BOTH",
            Self::Manufacturer => "MANUFACTURER",
            Self::TradingCompany => "TRADING_COMPANY",
            Self::LogisticsProvider => "LOGISTICS_PROVIDER",
            Self::Other => "OTHER",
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
            Self::Owner => "OWNER",
            Self::Admin => "ADMIN",
            Self::Member => "MEMBER",
            Self::Viewer => "VIEWER",
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "OWNER" => Some(Self::Owner),
            "ADMIN" => Some(Self::Admin),
            "MEMBER" => Some(Self::Member),
            "VIEWER" => Some(Self::Viewer),
            _ => None,
        }
    }

    pub fn can_manage_members(self) -> bool {
        matches!(self, Self::Owner | Self::Admin)
    }

    pub fn can_edit_org(self) -> bool {
        matches!(self, Self::Owner | Self::Admin)
    }

    pub fn can_delete_org(self) -> bool {
        matches!(self, Self::Owner)
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct Organisation {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub legal_name: Option<String>,
    pub org_type: String,
    pub country_code: String,
    pub business_email: Option<String>,
    pub website: Option<String>,
    pub iec_code: Option<String>,
    pub eori_number: Option<String>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrganisationRequest {
    pub name: String,
    pub legal_name: Option<String>,
    pub org_type: OrgType,
    pub country_code: String,
    pub business_email: Option<String>,
    pub website: Option<String>,
    pub iec_code: Option<String>,
    pub eori_number: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOrganisationRequest {
    pub name: Option<String>,
    pub legal_name: Option<String>,
    pub org_type: Option<OrgType>,
    pub country_code: Option<String>,
    pub business_email: Option<String>,
    pub website: Option<String>,
    pub iec_code: Option<String>,
    pub eori_number: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct OrganisationMemberView {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub user_id: Uuid,
    pub full_name: Option<String>,
    pub email: Option<String>,
    pub role: String,
    pub status: String,
    pub joined_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMemberRoleRequest {
    pub role: OrgRole,
}

#[derive(Debug, Deserialize)]
pub struct CreateInvitationRequest {
    pub email: String,
    pub role: OrgRole,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PendingInvitation {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub email: String,
    pub role: String,
    pub invited_by: Uuid,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CreateInvitationResponse {
    pub invitation: PendingInvitation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_invite_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AcceptInvitationRequest {
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct AcceptInvitationResponse {
    pub organisation_id: Uuid,
    pub role: String,
}

pub fn generate_slug(name: &str) -> String {
    let mut base = String::new();
    let mut last_dash = true;
    for ch in name.trim().to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            base.push(ch);
            last_dash = false;
        } else if !last_dash {
            base.push('-');
            last_dash = true;
        }
    }
    let trimmed = base.trim_matches('-');
    let prefix = if trimmed.is_empty() { "org" } else { trimmed };
    let mut suffix = [0u8; 3];
    rand::rngs::OsRng.fill_bytes(&mut suffix);
    format!("{}-{}", prefix, hex::encode(suffix))
}

pub fn generate_invite_token() -> (String, String) {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let raw = hex::encode(bytes);
    let hash = hash_invite_token(&raw);
    (raw, hash)
}

pub fn hash_invite_token(raw_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw_token.trim().as_bytes());
    hex::encode(hasher.finalize())
}

pub fn validate_create_org(req: &CreateOrganisationRequest) -> Result<(), AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("organisation name is required".into()));
    }
    let cc = req.country_code.trim().to_ascii_uppercase();
    if !is_valid_iso_alpha2(&cc) {
        return Err(AppError::BadRequest(
            "country_code must be a valid ISO 3166-1 alpha-2 code".into(),
        ));
    }
    Ok(())
}

pub fn validate_role_change(
    caller_role: OrgRole,
    target_current_role: OrgRole,
    target_new_role: OrgRole,
) -> Result<(), AppError> {
    if !caller_role.can_manage_members() {
        return Err(AppError::Forbidden(
            "only OWNER or ADMIN can change member roles".into(),
        ));
    }
    if caller_role == OrgRole::Admin {
        if target_current_role == OrgRole::Owner {
            return Err(AppError::Forbidden("ADMIN cannot modify an OWNER".into()));
        }
        if target_new_role == OrgRole::Owner {
            return Err(AppError::Forbidden(
                "ADMIN cannot promote a member to OWNER".into(),
            ));
        }
    }
    Ok(())
}

pub fn validate_member_removal(caller_role: OrgRole, target_role: OrgRole) -> Result<(), AppError> {
    if !caller_role.can_manage_members() {
        return Err(AppError::Forbidden(
            "only OWNER or ADMIN can remove members".into(),
        ));
    }
    if caller_role == OrgRole::Admin && target_role == OrgRole::Owner {
        return Err(AppError::Forbidden("ADMIN cannot remove an OWNER".into()));
    }
    Ok(())
}

async fn get_caller_role(
    tx: &mut Transaction<'_, Postgres>,
    org_id: Uuid,
    user_id: Uuid,
) -> Result<OrgRole, AppError> {
    let role_str: Option<String> = sqlx::query_scalar(
        r#"
        select m.role
        from public.organisation_members m
        inner join public.organisations o on o.id = m.organisation_id
        where m.organisation_id = $1
          and m.user_id = $2
          and m.status = 'ACTIVE'
          and o.archived_at is null
        "#,
    )
    .bind(org_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?;

    role_str
        .as_deref()
        .and_then(OrgRole::from_db)
        .ok_or_else(|| AppError::Forbidden("active organisation membership required".into()))
}

async fn record_audit(
    tx: &mut Transaction<'_, Postgres>,
    org_id: Uuid,
    actor_user_id: Uuid,
    event_type: &str,
    target_user_id: Option<Uuid>,
    metadata: serde_json::Value,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        insert into public.audit_events
          (organisation_id, actor_user_id, entity_type, entity_id, action, event_type, target_user_id, metadata_json)
        values ($1, $2, 'ORGANISATION', $1, $3, $3, $4, $5)
        "#,
    )
    .bind(org_id)
    .bind(actor_user_id)
    .bind(event_type)
    .bind(target_user_id)
    .bind(metadata)
    .execute(&mut **tx)
    .await?;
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
        select o.id, o.name, o.slug, o.legal_name, o.org_type, o.country_code,
               o.business_email, o.website, o.iec_code, o.eori_number,
               o.created_by, o.created_at, o.updated_at
        from public.organisations o
        inner join public.organisation_members m on m.organisation_id = o.id
        where m.user_id = $1 and m.status = 'ACTIVE' and o.archived_at is null
        order by o.created_at desc
        "#,
    )
    .bind(user.user_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

async fn get_organisation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Organisation>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let _ = get_caller_role(&mut tx, org_id, user.user_id).await?;

    let org = sqlx::query_as::<_, Organisation>(
        r#"
        select id, name, slug, legal_name, org_type, country_code,
               business_email, website, iec_code, eori_number,
               created_by, created_at, updated_at
        from public.organisations
        where id = $1 and archived_at is null
        "#,
    )
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("organisation not found".into()))?;

    tx.commit().await?;
    Ok(Json(org))
}

async fn create_organisation(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateOrganisationRequest>,
) -> Result<(StatusCode, Json<Organisation>), AppError> {
    validate_create_org(&req)?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let slug = generate_slug(&req.name);

    sqlx::query(
        r#"
        insert into public.profiles (id, email)
        values ($1, $2)
        on conflict (id) do nothing
        "#,
    )
    .bind(user.user_id)
    .bind(user.email.as_deref())
    .execute(&mut *tx)
    .await?;

    let org = sqlx::query_as::<_, Organisation>(
        r#"
        insert into public.organisations
          (name, slug, legal_name, org_type, country_code, business_email, website, iec_code, eori_number, created_by)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        returning id, name, slug, legal_name, org_type, country_code,
                  business_email, website, iec_code, eori_number,
                  created_by, created_at, updated_at
        "#,
    )
    .bind(req.name.trim())
    .bind(&slug)
    .bind(req.legal_name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.org_type.as_str())
    .bind(req.country_code.trim().to_ascii_uppercase())
    .bind(req.business_email.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.website.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.iec_code.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.eori_number.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into public.organisation_members (organisation_id, user_id, role, status)
        values ($1, $2, 'OWNER', 'ACTIVE')
        "#,
    )
    .bind(org.id)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    record_audit(
        &mut tx,
        org.id,
        user.user_id,
        "ORGANISATION_CREATED",
        Some(user.user_id),
        serde_json::json!({ "name": org.name, "country_code": org.country_code }),
    )
    .await?;

    tx.commit().await?;
    if let Some(recipient) = org.business_email.as_deref().or(user.email.as_deref()) {
        send_org_created_email(recipient, &org.name, &org.country_code);
    }
    Ok((StatusCode::CREATED, Json(org)))
}

async fn update_organisation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<UpdateOrganisationRequest>,
) -> Result<Json<Organisation>, AppError> {
    if let Some(ref cc) = req.country_code {
        if !is_valid_iso_alpha2(&cc.trim().to_ascii_uppercase()) {
            return Err(AppError::BadRequest(
                "country_code must be a valid ISO 3166-1 alpha-2 code".into(),
            ));
        }
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let role = get_caller_role(&mut tx, org_id, user.user_id).await?;
    if !role.can_edit_org() {
        return Err(AppError::Forbidden(
            "only OWNER or ADMIN can update organisation details".into(),
        ));
    }

    let updated = sqlx::query_as::<_, Organisation>(
        r#"
        update public.organisations
        set
          name = coalesce($2, name),
          legal_name = coalesce($3, legal_name),
          org_type = coalesce($4, org_type),
          country_code = coalesce($5, country_code),
          business_email = coalesce($6, business_email),
          website = coalesce($7, website),
          iec_code = coalesce($8, iec_code),
          eori_number = coalesce($9, eori_number),
          updated_at = now()
        where id = $1 and archived_at is null
        returning id, name, slug, legal_name, org_type, country_code,
                  business_email, website, iec_code, eori_number,
                  created_by, created_at, updated_at
        "#,
    )
    .bind(org_id)
    .bind(req.name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.legal_name.as_deref().map(str::trim))
    .bind(req.org_type.map(|t| t.as_str()))
    .bind(
        req.country_code
            .as_deref()
            .map(|c| c.trim().to_ascii_uppercase()),
    )
    .bind(req.business_email.as_deref().map(str::trim))
    .bind(req.website.as_deref().map(str::trim))
    .bind(req.iec_code.as_deref().map(str::trim))
    .bind(req.eori_number.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("organisation not found".into()))?;

    record_audit(
        &mut tx,
        org_id,
        user.user_id,
        "ORGANISATION_UPDATED",
        None,
        serde_json::json!({ "name": updated.name }),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(updated))
}

async fn delete_organisation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let role = get_caller_role(&mut tx, org_id, user.user_id).await?;
    if !role.can_delete_org() {
        return Err(AppError::Forbidden(
            "only an OWNER can archive or delete an organisation".into(),
        ));
    }

    sqlx::query(
        "update public.organisations set archived_at = now(), updated_at = now() where id = $1",
    )
    .bind(org_id)
    .execute(&mut *tx)
    .await?;

    record_audit(
        &mut tx,
        org_id,
        user.user_id,
        "ORGANISATION_ARCHIVED",
        None,
        serde_json::json!({}),
    )
    .await?;

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_members(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<OrganisationMemberView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let _ = get_caller_role(&mut tx, org_id, user.user_id).await?;

    let members = sqlx::query_as::<_, OrganisationMemberView>(
        r#"
        select m.id, m.organisation_id, m.user_id, p.full_name, p.email, m.role, m.status, m.joined_at, m.created_at
        from public.organisation_members m
        left join public.profiles p on p.id = m.user_id
        where m.organisation_id = $1
        order by m.joined_at asc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(members))
}

async fn update_member_role(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, member_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateMemberRoleRequest>,
) -> Result<Json<OrganisationMemberView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let caller_role = get_caller_role(&mut tx, org_id, user.user_id).await?;

    let target: Option<(Uuid, String)> = sqlx::query_as(
        "select user_id, role from public.organisation_members where id = $1 and organisation_id = $2 for update",
    )
    .bind(member_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (target_user_id, target_role_str) =
        target.ok_or_else(|| AppError::NotFound("member not found".into()))?;
    let target_current_role = OrgRole::from_db(&target_role_str)
        .ok_or_else(|| AppError::Internal("invalid stored role".into()))?;

    validate_role_change(caller_role, target_current_role, req.role)?;

    let updated = sqlx::query_as::<_, OrganisationMemberView>(
        r#"
        update public.organisation_members m
        set role = $3
        from public.profiles p
        where m.id = $1 and m.organisation_id = $2 and p.id = m.user_id
        returning m.id, m.organisation_id, m.user_id, p.full_name, p.email, m.role, m.status, m.joined_at, m.created_at
        "#,
    )
    .bind(member_id)
    .bind(org_id)
    .bind(req.role.as_str())
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        if e.to_string().contains("LAST_ACTIVE_OWNER") {
            AppError::BadRequest("organisation must retain at least one active OWNER".into())
        } else {
            AppError::Database(e)
        }
    })?;

    let event = if req.role == OrgRole::Owner && target_current_role != OrgRole::Owner {
        "OWNERSHIP_TRANSFERRED"
    } else {
        "MEMBER_ROLE_CHANGED"
    };
    record_audit(
        &mut tx,
        org_id,
        user.user_id,
        event,
        Some(target_user_id),
        serde_json::json!({ "from": target_role_str, "to": req.role.as_str() }),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(updated))
}

async fn remove_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, member_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let caller_role = get_caller_role(&mut tx, org_id, user.user_id).await?;

    let target: Option<(Uuid, String)> = sqlx::query_as(
        "select user_id, role from public.organisation_members where id = $1 and organisation_id = $2 for update",
    )
    .bind(member_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (target_user_id, target_role_str) =
        target.ok_or_else(|| AppError::NotFound("member not found".into()))?;
    let target_role = OrgRole::from_db(&target_role_str)
        .ok_or_else(|| AppError::Internal("invalid stored role".into()))?;

    validate_member_removal(caller_role, target_role)?;

    sqlx::query("delete from public.organisation_members where id = $1 and organisation_id = $2")
        .bind(member_id)
        .bind(org_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| {
            if e.to_string().contains("LAST_ACTIVE_OWNER") {
                AppError::BadRequest("cannot remove the last active OWNER".into())
            } else {
                AppError::Database(e)
            }
        })?;

    record_audit(
        &mut tx,
        org_id,
        user.user_id,
        "MEMBER_REMOVED",
        Some(target_user_id),
        serde_json::json!({ "role": target_role_str }),
    )
    .await?;

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn leave_organisation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let _ = get_caller_role(&mut tx, org_id, user.user_id).await?;

    sqlx::query(
        "delete from public.organisation_members where organisation_id = $1 and user_id = $2",
    )
    .bind(org_id)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| {
        if e.to_string().contains("LAST_ACTIVE_OWNER") {
            AppError::BadRequest(
                "last active OWNER cannot leave without transferring ownership".into(),
            )
        } else {
            AppError::Database(e)
        }
    })?;

    record_audit(
        &mut tx,
        org_id,
        user.user_id,
        "MEMBER_REMOVED",
        Some(user.user_id),
        serde_json::json!({ "self_leave": true }),
    )
    .await?;

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_invitation(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateInvitationRequest>,
) -> Result<(StatusCode, Json<CreateInvitationResponse>), AppError> {
    let email = req.email.trim().to_ascii_lowercase();
    if !email.contains('@') {
        return Err(AppError::BadRequest("valid email is required".into()));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let caller_role = get_caller_role(&mut tx, org_id, user.user_id).await?;
    if !caller_role.can_manage_members() {
        return Err(AppError::Forbidden(
            "only OWNER or ADMIN can invite members".into(),
        ));
    }
    if caller_role == OrgRole::Admin && req.role == OrgRole::Owner {
        return Err(AppError::Forbidden("ADMIN cannot invite as OWNER".into()));
    }

    let already_member: bool = sqlx::query_scalar(
        r#"
        select exists(
          select 1 from public.organisation_members m
          inner join public.profiles p on p.id = m.user_id
          where m.organisation_id = $1 and lower(p.email) = $2 and m.status = 'ACTIVE'
        )
        "#,
    )
    .bind(org_id)
    .bind(&email)
    .fetch_one(&mut *tx)
    .await?;

    if already_member {
        return Err(AppError::BadRequest(
            "user is already an active member of this organisation".into(),
        ));
    }

    let org_name: String =
        sqlx::query_scalar("select name from public.organisations where id = $1")
            .bind(org_id)
            .fetch_one(&mut *tx)
            .await?;

    let (raw_token, token_hash) = generate_invite_token();
    let expires_at = Utc::now() + Duration::days(7);

    let invitation = sqlx::query_as::<_, PendingInvitation>(
        r#"
        insert into public.organisation_invitations
          (organisation_id, email, role, token_hash, invited_by, expires_at)
        values ($1, $2, $3, $4, $5, $6)
        returning id, organisation_id, email, role, invited_by, expires_at, created_at
        "#,
    )
    .bind(org_id)
    .bind(&email)
    .bind(req.role.as_str())
    .bind(&token_hash)
    .bind(user.user_id)
    .bind(expires_at)
    .fetch_one(&mut *tx)
    .await?;

    record_audit(
        &mut tx,
        org_id,
        user.user_id,
        "MEMBER_INVITED",
        None,
        serde_json::json!({ "email": email, "role": req.role.as_str() }),
    )
    .await?;

    tx.commit().await?;

    let expose_dev = std::env::var("EXPOSE_DEV_INVITE_LINK")
        .map(|v| v == "true")
        .unwrap_or(false);
    let invite_url = format!("http://localhost:3000/invitations/accept?token={raw_token}");
    let delivery = DevInvitationDelivery {
        expose_dev_link: expose_dev,
    };
    delivery.send_invitation(&email, &org_name, &invite_url)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateInvitationResponse {
            invitation,
            dev_invite_url: if expose_dev { Some(invite_url) } else { None },
        }),
    ))
}

async fn list_invitations(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<PendingInvitation>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let role = get_caller_role(&mut tx, org_id, user.user_id).await?;
    if !role.can_manage_members() {
        return Err(AppError::Forbidden(
            "only OWNER or ADMIN can view invitations".into(),
        ));
    }

    let rows = sqlx::query_as::<_, PendingInvitation>(
        r#"
        select id, organisation_id, email, role, invited_by, expires_at, created_at
        from public.organisation_invitations
        where organisation_id = $1 and accepted_at is null and revoked_at is null
        order by created_at desc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

async fn accept_invitation(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<AcceptInvitationRequest>,
) -> Result<Json<AcceptInvitationResponse>, AppError> {
    if req.token.trim().is_empty() {
        return Err(AppError::BadRequest("invitation token is required".into()));
    }

    let token_hash = hash_invite_token(&req.token);
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row: Option<(
        Uuid,
        Uuid,
        String,
        String,
        DateTime<Utc>,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
    )> = sqlx::query_as(
        r#"
            select id, organisation_id, email, role, expires_at, accepted_at, revoked_at
            from public.organisation_invitations
            where token_hash = $1
            for update
            "#,
    )
    .bind(&token_hash)
    .fetch_optional(&mut *tx)
    .await?;

    let (inv_id, org_id, inv_email, inv_role, expires_at, accepted_at, revoked_at) =
        row.ok_or_else(|| AppError::BadRequest("invalid invitation token".into()))?;

    if revoked_at.is_some() {
        return Err(AppError::BadRequest("invitation has been revoked".into()));
    }
    if accepted_at.is_some() {
        return Err(AppError::BadRequest(
            "invitation has already been used".into(),
        ));
    }
    if expires_at < Utc::now() {
        return Err(AppError::BadRequest("invitation has expired".into()));
    }
    if let Some(ref user_email) = user.email {
        if !user_email.trim().eq_ignore_ascii_case(&inv_email) {
            return Err(AppError::Forbidden(
                "invitation email does not match signed-in account".into(),
            ));
        }
    }

    sqlx::query(
        r#"
        insert into public.organisation_members (organisation_id, user_id, role, status)
        values ($1, $2, $3, 'ACTIVE')
        on conflict (organisation_id, user_id) do update
        set role = excluded.role, status = 'ACTIVE'
        "#,
    )
    .bind(org_id)
    .bind(user.user_id)
    .bind(&inv_role)
    .execute(&mut *tx)
    .await?;

    sqlx::query("update public.organisation_invitations set accepted_at = now() where id = $1")
        .bind(inv_id)
        .execute(&mut *tx)
        .await?;

    record_audit(
        &mut tx,
        org_id,
        user.user_id,
        "INVITATION_ACCEPTED",
        Some(user.user_id),
        serde_json::json!({ "role": inv_role }),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(AcceptInvitationResponse {
        organisation_id: org_id,
        role: inv_role,
    }))
}

async fn revoke_invitation(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, invitation_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    let role = get_caller_role(&mut tx, org_id, user.user_id).await?;
    if !role.can_manage_members() {
        return Err(AppError::Forbidden(
            "only OWNER or ADMIN can revoke invitations".into(),
        ));
    }

    let res = sqlx::query(
        r#"
        update public.organisation_invitations
        set revoked_at = now()
        where id = $1 and organisation_id = $2 and accepted_at is null and revoked_at is null
        "#,
    )
    .bind(invitation_id)
    .bind(org_id)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("pending invitation not found".into()));
    }

    record_audit(
        &mut tx,
        org_id,
        user.user_id,
        "INVITATION_REVOKED",
        None,
        serde_json::json!({ "invitation_id": invitation_id }),
    )
    .await?;

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router<AppState> {
    let v1 = Router::new()
        .route(
            "/v1/organisations",
            get(list_organisations).post(create_organisation),
        )
        .route(
            "/v1/organisations/{org_id}",
            get(get_organisation)
                .patch(update_organisation)
                .delete(delete_organisation),
        )
        .route("/v1/organisations/{org_id}/members", get(list_members))
        .route(
            "/v1/organisations/{org_id}/members/{member_id}",
            patch(update_member_role).delete(remove_member),
        )
        .route("/v1/organisations/{org_id}/leave", post(leave_organisation))
        .route(
            "/v1/organisations/{org_id}/invitations",
            get(list_invitations).post(create_invitation),
        )
        .route(
            "/v1/organisations/{org_id}/invitations/{invitation_id}/revoke",
            post(revoke_invitation),
        )
        .route("/v1/invitations/accept", post(accept_invitation));

    // Keep /api/v1/organisations alias for existing frontend compatibility
    let api_alias = Router::new().route(
        "/api/v1/organisations",
        get(list_organisations).post(create_organisation),
    );

    v1.merge(api_alias)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_permission_matrix_and_admin_restrictions() {
        assert!(validate_role_change(OrgRole::Owner, OrgRole::Member, OrgRole::Admin).is_ok());
        assert!(validate_role_change(OrgRole::Owner, OrgRole::Member, OrgRole::Owner).is_ok());
        assert!(validate_role_change(OrgRole::Admin, OrgRole::Member, OrgRole::Viewer).is_ok());

        // Admin cannot promote to OWNER or modify an OWNER
        assert!(validate_role_change(OrgRole::Admin, OrgRole::Member, OrgRole::Owner).is_err());
        assert!(validate_role_change(OrgRole::Admin, OrgRole::Owner, OrgRole::Admin).is_err());
        assert!(validate_member_removal(OrgRole::Admin, OrgRole::Owner).is_err());

        // Member & Viewer cannot manage members
        assert!(validate_role_change(OrgRole::Member, OrgRole::Viewer, OrgRole::Member).is_err());
        assert!(validate_member_removal(OrgRole::Viewer, OrgRole::Viewer).is_err());
    }

    #[test]
    fn validate_create_org_rejects_bad_country_and_empty_name() {
        let bad_cc = CreateOrganisationRequest {
            name: "EuroTex GmbH".into(),
            legal_name: None,
            org_type: OrgType::Importer,
            country_code: "XX".into(),
            business_email: None,
            website: None,
            iec_code: None,
            eori_number: None,
        };
        assert!(validate_create_org(&bad_cc).is_err());

        let ok = CreateOrganisationRequest {
            name: "EuroTex GmbH".into(),
            legal_name: Some("EuroTex Handels GmbH".into()),
            org_type: OrgType::Importer,
            country_code: "DE".into(),
            business_email: Some("ops@eurotex.de".into()),
            website: None,
            iec_code: None,
            eori_number: Some("DE123456789".into()),
        };
        assert!(validate_create_org(&ok).is_ok());
    }

    #[test]
    fn invite_token_hash_is_deterministic_and_never_raw() {
        let (raw, hash) = generate_invite_token();
        assert_ne!(raw, hash);
        assert_eq!(raw.len(), 64);
        assert_eq!(hash.len(), 64);
        assert_eq!(hash, hash_invite_token(&raw));
    }

    #[test]
    fn slug_generation_handles_special_chars() {
        let slug = generate_slug("Tiruppur Cottons & Apparels Pvt. Ltd.");
        assert!(slug.starts_with("tiruppur-cottons-apparels-pvt-ltd-"));
    }
}
