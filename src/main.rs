use anyhow::Context;
use mcp_entityos::config;
use mcp_entityos::db;
use mcp_entityos::mcp;
use mcp_entityos::repositories;
use mcp_entityos::services;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use std::sync::{Arc, RwLock};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config =
        config::Config::from_env_or_file("config.toml").context("Failed to load config")?;

    let pool = db::connect(&config.database.url)
        .await
        .context("Failed to connect to database")?;

    db::run_migrations(&pool)
        .await
        .context("Failed to run migrations")?;

    let api_key = config.openai_api_key();
    if api_key.is_empty() {
        tracing::warn!("No OpenAI API key configured — semantic search will not work");
    }

    let embedding_service =
        services::embedding_service::EmbeddingService::new(&api_key, &config.openai.model);

    let type_repo = repositories::type_repository::TypeRepository::new(pool.clone());
    let entity_repo = repositories::entity_repository::EntityRepository::new(pool.clone());
    let relation_repo = repositories::relation_repository::RelationRepository::new(pool.clone());

    let type_service = services::type_service::TypeService::new(type_repo.clone());
    let search_service = services::search_service::SearchService::new(
        entity_repo.clone(),
        embedding_service.clone(),
    );
    let relation_service = services::relation_service::RelationService::new(
        relation_repo.clone(),
        entity_repo.clone(),
    );
    let entity_service = services::entity_service::EntityService::new(
        entity_repo.clone(),
        type_repo.clone(),
        relation_repo.clone(),
        embedding_service.clone(),
    );

    let mcp_server = mcp::McpServer {
        entity_service,
        relation_service,
        search_service,
        type_service,
        current_domain: Arc::new(RwLock::new(None)),
    };

    let ct = tokio_util::sync::CancellationToken::new();

    let mcp_service = StreamableHttpService::new(
        {
            let server = mcp_server.clone();
            move || Ok(server.clone())
        },
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default().with_cancellation_token(ct.child_token()),
    );

    let app = axum::Router::new()
        .nest_service("/mcp", mcp_service)
        .route("/health", axum::routing::get(|| async { "ok" }));

    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .context("Failed to bind address")?;

    tracing::info!("EntityOS MCP server listening on http://{}/mcp", addr);
    tracing::info!("Health check at http://{}/health", addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::signal::ctrl_c().await.ok();
            ct.cancel();
        })
        .await?;

    Ok(())
}
