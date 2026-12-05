//! Provider-independent model request types and reusable HTTP clients.
//! Applications own credentials, persistence and telemetry.
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub mod anthropic;
pub mod deepseek;
mod discovery;
mod http;
pub mod openai_compatible;
mod sse;

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("{0}")]
    Provider(String),
    #[error("{0}")]
    InvalidInput(String),
    /// A non-success HTTP response. The provider response body is never retained.
    #[error("{message}")]
    Http { status: u16, message: String },
    /// A transport failure. The message omits the request URL.
    #[error("{message}")]
    Transport {
        kind: TransportErrorKind,
        message: String,
    },
    #[error("Provider does not support multipart transcription uploads")]
    UnsupportedTranscription,
    #[error("Client transport does not implement {0}")]
    UnsupportedOperation(&'static str),
}

/// A transport failure category, not an instruction to retry a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum TransportErrorKind {
    Timeout,
    Connect,
    Request,
    Body,
    Other,
}

impl ClientError {
    /// Return a remote HTTP status when the operation reached an HTTP response.
    /// Transport failures and provider errors sent inside a successful response
    /// have no HTTP status here. A status does not imply an automatic retry.
    pub fn http_status(&self) -> Option<u16> {
        match self {
            Self::Http { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// Return the transport category, including failures while reading a response.
    pub fn transport_kind(&self) -> Option<TransportErrorKind> {
        match self {
            Self::Transport { kind, .. } => Some(*kind),
            _ => None,
        }
    }

    pub(crate) fn http(label: &str, status: reqwest::StatusCode) -> Self {
        Self::Http {
            status: status.as_u16(),
            message: format!("{label} {status}"),
        }
    }
}

/// HTTP timeouts applied to all operations, including streamed responses.
/// Dropping a request future also cancels it without spawning a background task.
#[derive(Debug, Clone, Copy)]
pub struct ClientOptions {
    pub connect_timeout: std::time::Duration,
    pub request_timeout: std::time::Duration,
}

impl Default for ClientOptions {
    fn default() -> Self {
        Self {
            connect_timeout: std::time::Duration::from_secs(15),
            request_timeout: std::time::Duration::from_secs(300),
        }
    }
}

#[derive(Clone)]
pub struct TranscriptionRequest {
    pub model: String,
    pub audio: Vec<u8>,
    pub mime_type: String,
    pub filename: String,
    pub language: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SpeechRequest {
    pub model: String,
    pub input: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
    pub response_format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<i64>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct CompletionResponse {
    pub content: String,
    pub token_count_input: Option<i64>,
    pub token_count_output: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<CompletionMetadata>,
}

// Debug output is often captured in application logs. Preserve useful sizes and
// routing metadata without printing user audio, prompts or model responses.
impl std::fmt::Debug for TranscriptionRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TranscriptionRequest")
            .field("model", &self.model)
            .field("audio_bytes", &self.audio.len())
            .field("mime_type", &self.mime_type)
            .field("language", &self.language)
            .finish_non_exhaustive()
    }
}
impl std::fmt::Debug for SpeechRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpeechRequest")
            .field("model", &self.model)
            .field("input_bytes", &self.input.len())
            .field("voice", &self.voice)
            .field("speed", &self.speed)
            .field("response_format", &self.response_format)
            .finish()
    }
}
impl std::fmt::Debug for ChatMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatMessage")
            .field("role", &self.role)
            .field("content_bytes", &self.content.len())
            .finish()
    }
}
impl std::fmt::Debug for CompletionResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompletionResponse")
            .field("content_bytes", &self.content.len())
            .field("token_count_input", &self.token_count_input)
            .field("token_count_output", &self.token_count_output)
            .field("metadata", &self.metadata)
            .finish()
    }
}

/// Selected provider metadata, using the provider’s native finish reason and usage fields.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct CompletionMetadata {
    pub response_id: Option<String>,
    pub model: Option<String>,
    pub finish_reason: Option<String>,
    pub usage: Option<serde_json::Value>,
}

impl std::fmt::Debug for CompletionMetadata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompletionMetadata")
            .field("response_id", &self.response_id)
            .field("model", &self.model)
            .field("finish_reason", &self.finish_reason)
            .field("usage_present", &self.usage.is_some())
            .finish()
    }
}

impl CompletionMetadata {
    pub(crate) fn merge(
        target: &mut Option<Self>,
        source: &serde_json::Value,
        finish_reason: Option<&serde_json::Value>,
    ) {
        let id = source.get("id").and_then(serde_json::Value::as_str);
        let model = source.get("model").and_then(serde_json::Value::as_str);
        let reason = finish_reason.and_then(serde_json::Value::as_str);
        let usage = source.get("usage").and_then(serde_json::Value::as_object);
        if id.is_none() && model.is_none() && reason.is_none() && usage.is_none() {
            return;
        }
        let meta = target.get_or_insert_with(Self::default);
        if let Some(value) = id {
            meta.response_id = Some(value.to_owned());
        }
        if let Some(value) = model {
            meta.model = Some(value.to_owned());
        }
        if let Some(value) = reason {
            meta.finish_reason = Some(value.to_owned());
        }
        if let Some(value) = usage {
            let accumulated = meta.usage.get_or_insert_with(|| serde_json::json!({}));
            if let Some(fields) = accumulated.as_object_mut() {
                fields.extend(value.clone());
            }
        }
    }
}

/// A model as advertised by the provider. Metadata is provider-specific and
/// does not imply that Studio or this client implements every capability.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredModel {
    pub id: String,
    pub display_name: Option<String>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPage {
    pub models: Vec<DiscoveredModel>,
    pub next_cursor: Option<String>,
}

/// Operations implemented by this transport, not a guarantee that a remote
/// provider or particular model offers them. Discover and configure models
/// separately, and handle runtime provider errors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TransportCapabilities {
    pub text_completion: bool,
    pub text_streaming: bool,
    pub model_discovery: bool,
    pub transcription: bool,
    pub speech: bool,
}

#[async_trait]
pub trait ModelGateway: Send + Sync {
    fn transport_capabilities(&self) -> TransportCapabilities {
        TransportCapabilities::default()
    }
    /// Whether this transport can request JSON-object output. A particular
    /// endpoint or model may still reject the option at runtime.
    fn supports_json_object_completion(&self) -> bool {
        false
    }
    async fn health_check(&self) -> Result<bool, ClientError>;
    /// Fetch one page; pass the returned cursor to retrieve the next page.
    async fn list_models_page(&self, _cursor: Option<&str>) -> Result<ModelPage, ClientError> {
        Err(ClientError::Provider(
            "This provider does not support model discovery".into(),
        ))
    }
    async fn run_completion(
        &self,
        request: CompletionRequest,
    ) -> Result<CompletionResponse, ClientError>;
    /// Request a JSON object without assuming every remote model supports it.
    /// The response is still validated by the adapter; no schema is implied.
    async fn run_json_completion(
        &self,
        _request: CompletionRequest,
    ) -> Result<CompletionResponse, ClientError> {
        Err(ClientError::UnsupportedOperation("JSON-object completion"))
    }
    /// The final result must be checked even if text has already been emitted.
    /// Dropping the returned future cancels the request.
    async fn stream_completion(
        &self,
        _request: CompletionRequest,
        _on_delta: &mut (dyn for<'a> FnMut(&'a str) + Send),
    ) -> Result<CompletionResponse, ClientError> {
        Err(ClientError::UnsupportedOperation("text streaming"))
    }
    async fn transcribe(&self, _request: TranscriptionRequest) -> Result<String, ClientError> {
        Err(ClientError::UnsupportedOperation("transcription"))
    }
    async fn generate_speech(&self, _request: SpeechRequest) -> Result<Vec<u8>, ClientError> {
        Err(ClientError::UnsupportedOperation("speech generation"))
    }
}

/// Explicit transport configuration. Credentials are supplied by the application
/// and this type deliberately does not implement Debug or serialization.
pub enum GatewayConfig {
    OpenAiCompatible {
        base_url: String,
        api_key: Option<String>,
        options: ClientOptions,
        completion: openai_compatible::CompletionOptions,
        stream_usage: bool,
        transcription_language: openai_compatible::TranscriptionLanguageMode,
    },
    Anthropic {
        base_url: String,
        api_key: String,
        options: ClientOptions,
    },
    DeepSeekVoice {
        base_url: String,
        api_key: String,
        options: ClientOptions,
    },
}

/// Construct a provider transport without selecting models or storing secrets.
pub fn create_gateway(config: GatewayConfig) -> Result<Box<dyn ModelGateway>, ClientError> {
    match config {
        GatewayConfig::OpenAiCompatible {
            base_url,
            api_key,
            options,
            completion,
            stream_usage,
            transcription_language,
        } => {
            let client = openai_compatible::OpenAiCompatibleClient::with_options(
                base_url, api_key, options,
            )?;
            Ok(Box::new(
                client
                    .with_completion_options(completion)
                    .with_stream_usage(stream_usage)
                    .with_transcription_language_mode(transcription_language),
            ))
        }
        GatewayConfig::Anthropic {
            base_url,
            api_key,
            options,
        } => Ok(Box::new(anthropic::AnthropicClient::with_options(
            base_url, api_key, options,
        )?)),
        GatewayConfig::DeepSeekVoice {
            base_url,
            api_key,
            options,
        } => Ok(Box::new(deepseek::DeepSeekVoiceClient::with_options(
            base_url, api_key, options,
        )?)),
    }
}

#[cfg(test)]
mod response_compatibility_tests {
    use super::*;

    #[test]
    fn gateway_factory_selects_transport_and_rejects_unsafe_urls() {
        let openai = create_gateway(GatewayConfig::OpenAiCompatible {
            base_url: "http://127.0.0.1:1234/v1".into(),
            api_key: None,
            options: ClientOptions::default(),
            completion: openai_compatible::CompletionOptions::default(),
            stream_usage: false,
            transcription_language: openai_compatible::TranscriptionLanguageMode::Auto,
        })
        .unwrap();
        assert!(openai.transport_capabilities().text_streaming);
        let voice = create_gateway(GatewayConfig::DeepSeekVoice {
            base_url: "https://api.deepseek.com".into(),
            api_key: "fixture".into(),
            options: ClientOptions::default(),
        })
        .unwrap();
        assert!(voice.transport_capabilities().speech);
        assert!(!voice.transport_capabilities().text_completion);
        let invalid = create_gateway(GatewayConfig::Anthropic {
            base_url: "https://user:secret@example.invalid".into(),
            api_key: "fixture".into(),
            options: ClientOptions::default(),
        });
        assert!(invalid.is_err());
        for url in [
            "https://user:secret@example.invalid",
            "https://example.invalid/v1?token=secret",
            "file:///tmp/model",
            "not a URL",
        ] {
            let invalid = create_gateway(GatewayConfig::OpenAiCompatible {
                base_url: url.into(),
                api_key: None,
                options: ClientOptions::default(),
                completion: openai_compatible::CompletionOptions::default(),
                stream_usage: false,
                transcription_language: openai_compatible::TranscriptionLanguageMode::Auto,
            });
            match invalid {
                Err(ClientError::InvalidInput(message)) => assert!(!message.contains("secret")),
                _ => panic!("invalid OpenAI-compatible URL was not rejected"),
            }
        }
    }

    #[test]
    fn debug_does_not_print_private_model_payloads() {
        let message = ChatMessage {
            role: "user".into(),
            content: "private prompt".into(),
        };
        let request = CompletionRequest {
            model: "fixture".into(),
            messages: vec![message.clone()],
            temperature: None,
            max_tokens: None,
        };
        let speech = SpeechRequest {
            model: "fixture".into(),
            input: "private speech".into(),
            voice: None,
            speed: None,
            response_format: "wav".into(),
        };
        let audio = TranscriptionRequest {
            model: "fixture".into(),
            audio: vec![101, 102, 103],
            mime_type: "audio/wav".into(),
            filename: "private-filename.wav".into(),
            language: None,
        };
        let response = CompletionResponse {
            content: "private reply".into(),
            ..Default::default()
        };
        assert!(!format!("{message:?} {request:?}").contains("private prompt"));
        assert!(!format!("{speech:?}").contains("private speech"));
        let audio_debug = format!("{audio:?}");
        assert!(!audio_debug.contains("101, 102, 103"));
        assert!(!audio_debug.contains("private-filename"));
        assert!(audio_debug.contains("audio_bytes: 3"));
        assert!(!format!("{response:?}").contains("private reply"));
    }

    #[test]
    fn debug_redacts_provider_usage_values_but_preserves_serialization() {
        let response = CompletionResponse {
            content: "private answer".into(),
            metadata: Some(CompletionMetadata {
                response_id: Some("response-123".into()),
                usage: Some(
                    serde_json::json!({"prompt_tokens": 4, "provider_details": {"private": "sensitive metadata"}}),
                ),
                ..Default::default()
            }),
            ..Default::default()
        };
        let debug = format!("{response:?}");
        assert!(!debug.contains("sensitive metadata"));
        assert!(!debug.contains("private answer"));
        assert!(debug.contains("response-123"));
        assert!(debug.contains("usage_present: true"));
        let serialized = serde_json::to_value(&response).unwrap();
        assert_eq!(
            serialized["metadata"]["usage"]["provider_details"]["private"],
            "sensitive metadata"
        );
    }

    struct LegacyGateway;

    #[async_trait]
    impl ModelGateway for LegacyGateway {
        async fn health_check(&self) -> Result<bool, ClientError> {
            Ok(true)
        }
        async fn run_completion(
            &self,
            _request: CompletionRequest,
        ) -> Result<CompletionResponse, ClientError> {
            Ok(CompletionResponse::default())
        }
    }

    #[test]
    fn existing_gateway_implementations_default_json_support_to_false() {
        let gateway: Box<dyn ModelGateway> = Box::new(LegacyGateway);
        assert!(!gateway.supports_json_object_completion());
    }

    #[test]
    fn old_json_without_metadata_round_trips_without_a_new_null_field() {
        let old =
            serde_json::json!({"content":"hello","token_count_input":null,"token_count_output":2});
        let response: CompletionResponse = serde_json::from_value(old.clone()).unwrap();
        assert!(response.metadata.is_none());
        assert_eq!(serde_json::to_value(response).unwrap(), old);
    }

    #[test]
    fn nested_blob_origin_is_opaque_without_recursive_overflow() {
        // RUSTSEC-2026-0592: older url releases overflowed the stack here.
        let value = format!("{}https://example.com/", "blob:".repeat(10_000));
        let parsed = url::Url::parse(&value).unwrap();
        assert!(matches!(parsed.origin(), url::Origin::Opaque(_)));
    }
}
