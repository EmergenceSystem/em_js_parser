use em_filter::{async_trait, AgentConfig, EmFilterError, Filter, FilterRunner};
use serde_json::{json, Value};

struct JsParserAgent;

#[async_trait]
impl Filter for JsParserAgent {
    async fn handle(&mut self, body: &str) -> Result<Value, EmFilterError> {
        tracing::info!(len = body.len(), "parsing javascript source");
        let tree = js_parser::parse(body.to_string());
        let tree_val = serde_json::to_value(&tree)?;
        Ok(json!([{
            "type": "aleph_tree",
            "properties": {
                "source_language": "javascript",
                "tree": tree_val
            }
        }]))
    }

    fn capabilities(&self) -> Vec<String> {
        vec!["parser".into(), "javascript".into()]
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    FilterRunner::new("em_js_parser", JsParserAgent, AgentConfig::default())
        .run()
        .await
        .unwrap();
}
