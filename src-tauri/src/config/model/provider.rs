use super::api_type::ApiType;

// 简化：暂用 String 作为 ID 类型；可替换为 uuid::Uuid。
pub type ProviderId = String;
pub type ProviderModelId = String;
pub type ProviderTokenId = String;

#[derive(Clone, Debug)]
pub struct Provider {
    pub id: ProviderId,
    pub name: String,
    pub endpoint: String,
    pub api_type: ApiType,
    pub default_use: bool,
    pub models: Vec<ProviderModel>,
    pub tokens: Vec<ProviderToken>,
}

#[derive(Clone, Debug)]
pub struct ProviderModel {
    pub id: ProviderModelId,
    pub provider_id: ProviderId,
    pub model_name: String,
}

#[derive(Clone, Debug)]
pub struct ProviderToken {
    pub id: ProviderTokenId,
    pub provider_id: ProviderId,
    pub token: String,
}

