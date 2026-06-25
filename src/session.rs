use serde::Serialize;
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Domain,
    Graph,
}

#[derive(Debug, Clone)]
pub struct SessionState {
    pub scope: Scope,
    pub domain_id: Option<Uuid>,
    pub domain_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DomainInfo {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionInfo {
    pub session_id: String,
    pub scope: Scope,
    pub available_domains: Vec<DomainInfo>,
    pub current_domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("session not found: {0}")]
    SessionNotFound(String),
    #[error("domain not found: {0}")]
    DomainNotFound(String),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

#[derive(Clone)]
pub struct SessionManager {
    sessions: Arc<RwLock<HashMap<String, SessionState>>>,
    pool: PgPool,
}

impl SessionManager {
    pub fn new(pool: PgPool) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            pool,
        }
    }

    pub async fn init_session(&self) -> Result<SessionInfo, SessionError> {
        let session_id = Uuid::new_v4().to_string();
        let domains = self.list_domain_entities().await?;

        let (scope, reason, message) = if domains.is_empty() {
            (
                Scope::Graph,
                Some("No domains found.".to_string()),
                Some("Create a Domain or work directly on the graph.".to_string()),
            )
        } else {
            (Scope::Domain, None, None)
        };

        let state = SessionState {
            scope: scope.clone(),
            domain_id: None,
            domain_name: None,
        };

        self.sessions
            .write()
            .await
            .insert(session_id.clone(), state);

        Ok(SessionInfo {
            session_id,
            scope,
            available_domains: domains,
            current_domain: None,
            reason,
            message,
        })
    }

    pub async fn select_domain(
        &self,
        session_id: &str,
        domain_name: &str,
    ) -> Result<SessionInfo, SessionError> {
        let domains = self.list_domain_entities().await?;

        let domain = domains
            .iter()
            .find(|d| d.name == domain_name)
            .ok_or_else(|| SessionError::DomainNotFound(domain_name.to_string()))?;

        let state = SessionState {
            scope: Scope::Domain,
            domain_id: Some(domain.id),
            domain_name: Some(domain.name.clone()),
        };

        let mut sessions = self.sessions.write().await;
        sessions.insert(session_id.to_string(), state);

        Ok(SessionInfo {
            session_id: session_id.to_string(),
            scope: Scope::Domain,
            available_domains: domains,
            current_domain: Some(domain_name.to_string()),
            reason: None,
            message: None,
        })
    }

    pub async fn set_graph_scope(&self, session_id: &str) -> Result<SessionInfo, SessionError> {
        let domains = self.list_domain_entities().await?;

        let state = SessionState {
            scope: Scope::Graph,
            domain_id: None,
            domain_name: None,
        };

        let mut sessions = self.sessions.write().await;
        sessions.insert(session_id.to_string(), state);

        Ok(SessionInfo {
            session_id: session_id.to_string(),
            scope: Scope::Graph,
            available_domains: domains,
            current_domain: None,
            reason: None,
            message: None,
        })
    }

    pub async fn get_session_info(&self, session_id: &str) -> Option<SessionInfo> {
        let sessions = self.sessions.read().await;
        let state = sessions.get(session_id)?;

        let domains = self.list_domain_entities().await.ok()?;

        Some(SessionInfo {
            session_id: session_id.to_string(),
            scope: state.scope.clone(),
            available_domains: domains,
            current_domain: state.domain_name.clone(),
            reason: None,
            message: None,
        })
    }

    async fn list_domain_entities(&self) -> Result<Vec<DomainInfo>, sqlx::Error> {
        let rows = sqlx::query_as::<_, (Uuid, String)>(
            r#"SELECT e.id, e.title
               FROM entities e
               JOIN entity_types t ON e.type_id = t.id
               WHERE t.name = 'Domain'
               ORDER BY e.title"#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|(id, name)| DomainInfo { id, name })
            .collect())
    }
}
