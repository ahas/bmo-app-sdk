//! The server: the tools listed, and each call dispatched to its tool.

use std::future::Future;
use std::sync::Arc;

use bmo_app_openapi::generated;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    InitializeResult, ListToolsResult, PaginatedRequestParams, ServerCapabilities, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use schemars::Schema;
use schemars::generate::{Contract, SchemaGenerator};
use serde_json::Value;

/// One tool of a service's list.
pub trait McpTool: Send + Sync + 'static {
    /// What the tool's call is made through.
    type Client: Send + Sync + 'static;

    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn input(&self, generator: &mut SchemaGenerator) -> Schema;
    fn output(&self, generator: &mut SchemaGenerator) -> Schema;

    /// The call with the tool's arguments: the answer, or the content of the failure.
    fn call(
        &self,
        client: &Self::Client,
        arguments: Value,
    ) -> impl Future<Output = Result<Value, Value>> + Send;
}

/// What a service's server says of itself.
pub struct About {
    pub name: &'static str,
    pub version: &'static str,
    /// What a harness does first, told as the server starts.
    pub instructions: &'static str,
    /// The contract the inputs are written under.
    pub input: fn() -> Contract,
    /// The contract the outputs are written under.
    pub output: fn() -> Contract,
    /// The sentence refusing a tool that is not listed.
    pub missing: fn(&str) -> String,
}

/// The server over a service's tools.
pub struct Server<T: McpTool> {
    about: About,
    client: T::Client,
    tools: Vec<T>,
}

impl<T: McpTool> Server<T> {
    pub fn new(about: About, client: T::Client, tools: Vec<T>) -> Self {
        Self {
            about,
            client,
            tools,
        }
    }

    /// The tools as MCP lists them, each input and output a schema of its own.
    pub fn listed(&self) -> Vec<Tool> {
        self.tools
            .iter()
            .map(|tool| {
                let input = generated((self.about.input)(), |generator| tool.input(generator));
                let output = generated((self.about.output)(), |generator| tool.output(generator));
                let mut listed = Tool::new(tool.name(), tool.description(), input);
                listed.output_schema = Some(Arc::new(output));
                listed
            })
            .collect()
    }
}

impl<T: McpTool> ServerHandler for Server<T> {
    fn get_info(&self) -> InitializeResult {
        let mut info = InitializeResult::new(ServerCapabilities::builder().enable_tools().build());
        let mut server = Implementation::default();
        server.name = self.about.name.to_owned();
        server.version = self.about.version.to_owned();
        info.server_info = server;
        info.instructions = Some(self.about.instructions.to_owned());
        info
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(self.listed()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let Some(tool) = self.tools.iter().find(|tool| tool.name() == request.name) else {
            return Err(ErrorData::invalid_params(
                (self.about.missing)(&request.name),
                None,
            ));
        };
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        // A failure carries no structured content, which would be read against the output schema.
        let result = match tool.call(&self.client, arguments).await {
            Ok(answer) => CallToolResult::structured(answer),
            Err(content) => CallToolResult::error(vec![ContentBlock::text(content.to_string())]),
        };
        Ok(CallToolResponse::Complete(result))
    }
}

/// The server run on standard input and output until its harness closes them.
pub async fn serve<T: McpTool>(server: Server<T>) -> Result<(), String> {
    let running = server
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|why| format!("the MCP session did not start: {why}"))?;
    running
        .waiting()
        .await
        .map(|_| ())
        .map_err(|why| format!("the MCP session ended in a failure: {why}"))
}
