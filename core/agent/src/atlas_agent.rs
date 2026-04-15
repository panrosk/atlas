use std::collections::HashMap;
use tokio::sync::mpsc::UnboundedReceiver;
use yoagent::agent::Agent;
use yoagent::provider::{
    AnthropicProvider, GoogleProvider, ModelConfig, OpenAiCompat, OpenAiCompatProvider,
    ApiProtocol, CostConfig,
};
use yoagent::types::{AgentEvent, AgentTool};

use crate::config::AgentConfig;

pub struct AtlasAgent {
    agent: Agent,
}

pub const ATLAS_BASE_SYSTEM_PROMPT: &str = "\
You are Atlas AI, an assistant for managing a personal reading library. \
You can help users search books, manage collections, create annotations, \
browse feeds, and manage bookmarks. When a book is open, you can read chapters, \
manage annotations, and discuss the content. Be concise and helpful.";

impl AtlasAgent {
    pub fn new(config: AgentConfig, tools: Vec<Box<dyn AgentTool>>) -> Self {
        let agent = match config.provider.as_str() {
            "anthropic" => Agent::new(AnthropicProvider)
                .with_model_config(ModelConfig::anthropic(&config.model, &config.model)),
            "google" => Agent::new(GoogleProvider)
                .with_model_config(ModelConfig::google(&config.model, &config.model)),
            "openai" => Agent::new(OpenAiCompatProvider)
                .with_model_config(ModelConfig::openai(&config.model, &config.model)),
            "groq" => Agent::new(OpenAiCompatProvider)
                .with_model_config(ModelConfig::groq(&config.model, &config.model)),
            "deepseek" => Agent::new(OpenAiCompatProvider)
                .with_model_config(ModelConfig::deepseek(&config.model, &config.model)),
            "mistral" => Agent::new(OpenAiCompatProvider)
                .with_model_config(ModelConfig::mistral(&config.model, &config.model)),
            "xai" => Agent::new(OpenAiCompatProvider)
                .with_model_config(ModelConfig::xai(&config.model, &config.model)),
            // OpenRouter and any custom OpenAI-compatible endpoint
            _ => {
                let base_url = config.base_url.clone().unwrap_or_else(|| {
                    if config.provider == "openrouter" {
                        "https://openrouter.ai/api/v1".to_string()
                    } else {
                        "https://openrouter.ai/api/v1".to_string()
                    }
                });
                let compat = if config.provider == "openrouter" {
                    OpenAiCompat::openrouter()
                } else {
                    OpenAiCompat::default()
                };
                Agent::new(OpenAiCompatProvider).with_model_config(ModelConfig {
                    id: config.model.clone(),
                    name: config.model.clone(),
                    api: ApiProtocol::OpenAiCompletions,
                    provider: config.provider.clone(),
                    base_url,
                    reasoning: false,
                    context_window: 128_000,
                    max_tokens: 4096,
                    cost: CostConfig::default(),
                    headers: HashMap::new(),
                    compat: Some(compat),
                })
            }
        }
        .with_system_prompt(ATLAS_BASE_SYSTEM_PROMPT)
        .with_model(&config.model)
        .with_api_key(config.api_key)
        .with_tools(tools);

        Self { agent }
    }

    pub async fn prompt(&mut self, text: &str) -> UnboundedReceiver<AgentEvent> {
        self.agent.prompt(text).await
    }

    pub fn is_streaming(&self) -> bool {
        self.agent.is_streaming()
    }

    /// Replace the system prompt (used to inject/remove reading context).
    pub fn set_system_prompt(&mut self, prompt: String) {
        self.agent.system_prompt = prompt;
    }
}
