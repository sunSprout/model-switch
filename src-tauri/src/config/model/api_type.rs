#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ApiType {
    OpenAI,
    Anthropic,
    Other(String),
}

