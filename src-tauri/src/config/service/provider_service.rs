use crate::config::biz::provider_repo::ProviderRepo;

// 用例编排骨架（不实现逻辑）。
pub struct ProviderService<R: ProviderRepo> {
    pub repo: R,
}

