use crate::audit::AuditLog;
use crate::auth::Claims;
use crate::db::Database;
use crate::error::ApiError;
use crate::models::{AtualizarProdutoRequest, CriarProdutoRequest, Produto};
use crate::validation::validar_uuid;
use axum::{
    extract::{ConnectInfo, Path, State},
    http::StatusCode,
    Extension, Json,
};
use std::net::SocketAddr;
use std::sync::Arc;

pub async fn health_check() -> &'static str {
    "OK"
}

pub async fn criar_produto(
    State(db): State<Arc<Database>>,
    Extension(claims): Extension<Claims>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(payload): Json<CriarProdutoRequest>,
) -> Result<(StatusCode, Json<Produto>), ApiError> {
    // Validate input
    payload.validar()
        .map_err(|e| {
            AuditLog::log_validation_error(
                "/api/produtos",
                "POST",
                &format!("{:?}", e),
                Some(addr.ip().to_string()),
            );
            ApiError::ValidationError(format!("Validation failed: {:?}", e))
        })?;

    let produto = Produto::novo(payload.nome, payload.descricao, payload.preco, payload.quantidade);

    db.criar(&produto)?;

    AuditLog::log_success(
        Some(claims.sub),
        "CREATE_PRODUTO",
        &format!("/api/produtos/{}", produto.id),
        "POST",
        Some(addr.ip().to_string()),
    );

    Ok((StatusCode::CREATED, Json(produto)))
}

pub async fn obter_produto(
    State(db): State<Arc<Database>>,
    Extension(claims): Extension<Claims>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(id): Path<String>,
) -> Result<Json<Produto>, ApiError> {
    validar_uuid(&id)
        .map_err(|_| {
            AuditLog::log_validation_error(
                &format!("/api/produtos/{}", id),
                "GET",
                "Invalid UUID format",
                Some(addr.ip().to_string()),
            );
            ApiError::InvalidId
        })?;

    let produto = db.obter_por_id(&id)?.ok_or(ApiError::NotFound)?;

    AuditLog::log_success(
        Some(claims.sub),
        "GET_PRODUTO",
        &format!("/api/produtos/{}", id),
        "GET",
        Some(addr.ip().to_string()),
    );

    Ok(Json(produto))
}

pub async fn listar_produtos(
    State(db): State<Arc<Database>>,
    Extension(claims): Extension<Claims>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<Json<Vec<Produto>>, ApiError> {
    let produtos = db.listar()?;

    AuditLog::log_success(
        Some(claims.sub),
        "LIST_PRODUTOS",
        "/api/produtos",
        "GET",
        Some(addr.ip().to_string()),
    );

    Ok(Json(produtos))
}

pub async fn atualizar_produto(
    State(db): State<Arc<Database>>,
    Extension(claims): Extension<Claims>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(id): Path<String>,
    Json(payload): Json<AtualizarProdutoRequest>,
) -> Result<Json<Produto>, ApiError> {
    validar_uuid(&id)
        .map_err(|_| {
            AuditLog::log_validation_error(
                &format!("/api/produtos/{}", id),
                "PUT",
                "Invalid UUID format",
                Some(addr.ip().to_string()),
            );
            ApiError::InvalidId
        })?;

    payload.validar()
        .map_err(|e| {
            AuditLog::log_validation_error(
                &format!("/api/produtos/{}", id),
                "PUT",
                &format!("{:?}", e),
                Some(addr.ip().to_string()),
            );
            ApiError::ValidationError(format!("Validation failed: {:?}", e))
        })?;

    let _produto = db.obter_por_id(&id)?.ok_or(ApiError::NotFound)?;

    db.atualizar(&id, payload.nome, payload.descricao, payload.preco, payload.quantidade)?;

    let produto = db.obter_por_id(&id)?.ok_or(ApiError::NotFound)?;

    AuditLog::log_success(
        Some(claims.sub),
        "UPDATE_PRODUTO",
        &format!("/api/produtos/{}", id),
        "PUT",
        Some(addr.ip().to_string()),
    );

    Ok(Json(produto))
}

pub async fn deletar_produto(
    State(db): State<Arc<Database>>,
    Extension(claims): Extension<Claims>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    validar_uuid(&id)
        .map_err(|_| {
            AuditLog::log_validation_error(
                &format!("/api/produtos/{}", id),
                "DELETE",
                "Invalid UUID format",
                Some(addr.ip().to_string()),
            );
            ApiError::InvalidId
        })?;

    let _produto = db.obter_por_id(&id)?.ok_or(ApiError::NotFound)?;

    db.deletar(&id)?;

    AuditLog::log_success(
        Some(claims.sub),
        "DELETE_PRODUTO",
        &format!("/api/produtos/{}", id),
        "DELETE",
        Some(addr.ip().to_string()),
    );

    Ok(StatusCode::NO_CONTENT)
}