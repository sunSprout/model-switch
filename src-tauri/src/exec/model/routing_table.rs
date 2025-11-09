use std::collections::HashMap;

use crate::config::model::api_type::ApiType;
use super::routing_target::RoutingTarget;

// 运行时路由表：按 (api_type, model_name) 查找。
#[derive(Default)]
pub struct RoutingTable {
    pub table: HashMap<(ApiType, String), RoutingTarget>,
    pub default_target: Option<RoutingTarget>,
}

