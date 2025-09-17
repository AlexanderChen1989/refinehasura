use serde::{Deserialize, Serialize};

// The final standard API response structure sent to the client
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub code: u16,
    pub message: String,
    pub data: Option<T>,
}

// The structure of the variables that will be sent as the JSON body to the Hasura REST endpoint
#[derive(Serialize, Debug)]
pub struct GraphQLVariables {
    #[serde(rename = "where")]
    pub where_clause: serde_json::Value,
    pub limit: i64,
    pub offset: i64,
}

// Structure to capture raw query parameters from the client request
#[derive(Deserialize, Debug)]
pub struct RawQueryParams(pub std::collections::HashMap<String, String>);

// The structure of a successful response from Hasura (we only care about the 'data' part)
#[derive(Deserialize, Debug)]
pub struct HasuraSuccessResponse {
    pub data: serde_json::Value,
}

// The structure of an error response from Hasura
#[derive(Deserialize, Debug)]
pub struct HasuraErrorResponse {
    pub errors: Vec<HasuraError>,
}

#[derive(Deserialize, Debug)]
pub struct HasuraError {
    pub message: String,
}
