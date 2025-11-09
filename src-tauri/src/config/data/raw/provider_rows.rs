// Provider 聚合的扁平化 Row 结构（用于 DB 持久化与加载）。
#[derive(Clone, Debug)]
pub struct ProviderRow {
    pub id: String,
    pub name: String,
    pub endpoint: String,
    pub api_type: String, // ApiType 的序列化表示
    pub default_use: bool,
}

#[derive(Clone, Debug)]
pub struct ProviderModelRow {
    pub id: String,
    pub provider_id: String,
    pub model_name: String,
}

#[derive(Clone, Debug)]
pub struct ProviderTokenRow {
    pub id: String,
    pub provider_id: String,
    pub token: String,
}

