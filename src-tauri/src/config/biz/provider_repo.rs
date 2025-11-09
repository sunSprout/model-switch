use crate::config::model::api_type::ApiType;
use crate::config::model::error::ConfigError;
use crate::config::model::provider::{Provider, ProviderId};

// Provider 聚合的仓储接口（端口）。
pub trait ProviderRepo {
    fn save(&self, provider: &Provider) -> Result<(), ConfigError>;
    fn find_by_id(&self, id: &ProviderId) -> Result<Provider, ConfigError>;
    fn list_all(&self) -> Result<Vec<Provider>, ConfigError>;
    fn list_by_type(&self, api_type: &ApiType) -> Result<Vec<Provider>, ConfigError>;
    fn delete(&self, id: &ProviderId) -> Result<(), ConfigError>;
}

