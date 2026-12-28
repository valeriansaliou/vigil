// Vigil
//
// Microservices Status Page
// Copyright: 2025, Valerian Saliou <valerian@valeriansaliou.name>
// License: Mozilla Public License v2.0 (MPL v2.0)

use rmcp::{
    handler::server::{
        router::tool::ToolRouter,
        wrapper::{Json, Parameters},
    },
    model::{ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router, ServerHandler,
};

use super::payload::StatusReportResponsePayload;

#[derive(serde::Deserialize, schemars::JsonSchema)]
pub struct ProbesRequest {}

#[derive(Clone)]
pub struct Probes {
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Probes {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Returns all Vigil Status Page services and nodes and reports their status (healthy, sick, dead)"
    )]
    fn get_report(
        &self,
        Parameters(_): Parameters<ProbesRequest>,
    ) -> Json<StatusReportResponsePayload> {
        Json(StatusReportResponsePayload::build())
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Probes {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions("Vigil MCP Server. Use this server to get the status report of all Vigil Status Page services and nodes.")
    }
}
