// 扁平只读目标，供转发时直接使用。
#[derive(Clone, Debug)]
pub struct RoutingTarget {
    pub final_endpoint: String,
    pub authorization_token: String,
    pub final_model_name: String,
}

