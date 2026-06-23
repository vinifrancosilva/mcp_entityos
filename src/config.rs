use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub mcp: McpConfig,
    pub openai: OpenAiConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct McpConfig {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OpenAiConfig {
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Failed to parse config: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("Config file not found and required environment variable {0} is not set")]
    MissingEnv(String),
}

impl Config {
    pub fn from_file(path: &str) -> Result<Self, ConfigError> {
        let contents = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&contents)?;
        Ok(config)
    }

    pub fn from_env_or_file(path: &str) -> Result<Self, ConfigError> {
        let mut config = match std::fs::read_to_string(path) {
            Ok(contents) => toml::from_str::<Config>(&contents)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config {
                database: DatabaseConfig {
                    url: std::env::var("DATABASE_URL").map_err(|_| {
                        ConfigError::MissingEnv("DATABASE_URL".into())
                    })?,
                },
                server: ServerConfig {
                    host: std::env::var("SERVER_HOST")
                        .unwrap_or_else(|_| "0.0.0.0".into()),
                    port: std::env::var("SERVER_PORT")
                        .ok()
                        .and_then(|p| p.parse().ok())
                        .unwrap_or(3000),
                },
                mcp: McpConfig {
                    name: std::env::var("MCP_NAME")
                        .unwrap_or_else(|_| "EntityOS".into()),
                    version: std::env::var("MCP_VERSION")
                        .unwrap_or_else(|_| "0.1.0".into()),
                },
                openai: OpenAiConfig {
                    api_key: std::env::var("OPENAI_API_KEY").unwrap_or_default(),
                    model: std::env::var("OPENAI_MODEL")
                        .unwrap_or_else(|_| "text-embedding-3-small".into()),
                },
            },
            Err(e) => return Err(ConfigError::Io(e)),
        };

        if let Ok(url) = std::env::var("DATABASE_URL") {
            config.database.url = url;
        }
        if let Ok(host) = std::env::var("SERVER_HOST") {
            config.server.host = host;
        }
        if let Ok(port_str) = std::env::var("SERVER_PORT") {
            if let Ok(port) = port_str.parse() {
                config.server.port = port;
            }
        }
        if let Ok(api_key) = std::env::var("OPENAI_API_KEY") {
            config.openai.api_key = api_key;
        }
        if let Ok(model) = std::env::var("OPENAI_MODEL") {
            config.openai.model = model;
        }

        Ok(config)
    }

    pub fn openai_api_key(&self) -> String {
        std::env::var("OPENAI_API_KEY")
            .unwrap_or_else(|_| self.openai.api_key.clone())
    }
}
