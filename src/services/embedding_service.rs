use async_openai::{
    Client,
    config::OpenAIConfig,
    types::embeddings::{CreateEmbeddingRequestArgs, EmbeddingInput},
};
use pgvector::Vector;

#[derive(Clone)]
pub struct EmbeddingService {
    client: Client<OpenAIConfig>,
    model: String,
}

impl EmbeddingService {
    pub fn new(api_key: &str, model: &str) -> Self {
        let config = OpenAIConfig::new().with_api_key(api_key.to_string());
        let client = Client::with_config(config);
        Self {
            client,
            model: model.to_string(),
        }
    }

    pub async fn generate_embedding(
        &self,
        title: &str,
        content: &serde_json::Value,
    ) -> Result<Vector, anyhow::Error> {
        let input_text = format!("{} {}", title, content);

        let request = CreateEmbeddingRequestArgs::default()
            .model(&self.model)
            .input(EmbeddingInput::from(input_text))
            .build()?;

        let response = self.client.embeddings().create(request).await?;

        let data = response
            .data
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("No embedding returned from OpenAI"))?;

        let embedding = Vector::from(data.embedding);
        Ok(embedding)
    }
}
