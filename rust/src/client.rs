use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub name: String,
    #[serde(default)]
    pub digest: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub modified_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateRequest {
    pub model: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(default = "default_true")]
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<serde_json::Value>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateChunk {
    pub model: String,
    pub response: String,
    #[serde(default)]
    pub done: bool,
    pub done_reason: Option<String>,
    pub total_duration: Option<u64>,
    pub eval_count: Option<u32>,
    pub eval_duration: Option<u64>,
}

pub struct ArkClient {
    base_url: String,
    client: reqwest::Client,
}

impl ArkClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(300))
                .build()
                .unwrap(),
        }
    }

    pub async fn list_models(&self) -> anyhow::Result<Vec<ModelInfo>> {
        let url = format!("{}/api/tags", self.base_url);
        let resp = self.client.get(&url).send().await?;
        let data: serde_json::Value = resp.json().await?;
        let list = data["models"].as_array().cloned().unwrap_or_default();
        let mut models = Vec::new();
        for item in list {
            if let Ok(m) = serde_json::from_value::<ModelInfo>(item) {
                models.push(m);
            }
        }
        Ok(models)
    }

    pub async fn generate_stream<F>(
        &self,
        req: GenerateRequest,
        mut on_chunk: F,
    ) -> anyhow::Result<Option<GenerateChunk>>
    where
        F: FnMut(GenerateChunk) -> bool,
    {
        let url = format!("{}/api/generate", self.base_url);
        let response = self.client.post(&url).json(&req).send().await?;
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!("Server error {status}: {text}"));
        }

        let mut stream = response.bytes_stream();
        let mut buffer = String::new();
        let mut final_chunk = None;

        while let Some(chunk) = stream.next().await {
            let bytes = chunk?;
            buffer.push_str(&String::from_utf8_lossy(&bytes));
            while let Some(pos) = buffer.find('\n') {
                let line: String = buffer.drain(..=pos).collect();
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if let Ok(c) = serde_json::from_str::<GenerateChunk>(line) {
                    let is_done = c.done;
                    if is_done {
                        final_chunk = Some(c.clone());
                    }
                    if !on_chunk(c) || is_done {
                        return Ok(final_chunk);
                    }
                }
            }
        }
        Ok(final_chunk)
    }
}
