use crate::model::{
    ApiResponse, HasuraErrorResponse, HasuraSuccessResponse, RawQueryParams,
};
use crate::transformer::transform_query_params;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use reqwest::Client;
use std::sync::Arc;

// AppState holds shared state, like the HTTP client and config values
#[derive(Clone)]
pub struct AppState {
    pub http_client: Client,
    pub upstream_url: Arc<String>,
}

// The main handler function for our axum service
pub async fn proxy_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<RawQueryParams>,
) -> impl IntoResponse {
    // 1. Transform incoming query params into Hasura-compatible variables
    let variables = transform_query_params(&params);

    // 2. Send the request to the upstream Hasura REST endpoint
    let upstream_res = state
        .http_client
        .post(state.upstream_url.as_str())
        .json(&variables)
        .send()
        .await;

    let resp = match upstream_res {
        Ok(resp) => resp,
        Err(e) => {
            // Handle network errors when trying to reach the upstream
            return (
                StatusCode::BAD_GATEWAY,
                Json(ApiResponse {
                    code: StatusCode::BAD_GATEWAY.as_u16(),
                    message: format!("Upstream request failed: {}", e),
                    data: None::<()>,
                }),
            )
                .into_response();
        }
    };

    let status = resp.status();
    let body_bytes = match resp.bytes().await {
        Ok(bytes) => bytes,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    code: StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                    message: "Failed to read upstream response body".to_string(),
                    data: None::<()>,
                }),
            )
                .into_response();
        }
    };

    // 3. Process the upstream response
    if status.is_success() {
        // Attempt to parse a successful response from Hasura
        match serde_json::from_slice::<HasuraSuccessResponse>(&body_bytes) {
            Ok(success_resp) => (
                StatusCode::OK,
                Json(ApiResponse {
                    code: StatusCode::OK.as_u16(),
                    message: "success".to_string(),
                    data: Some(success_resp.data),
                }),
            )
                .into_response(),
            Err(_) => {
                // If parsing fails, it might be a Hasura error even with a 2xx status
                // Try parsing as an error
                parse_as_error_response(status, &body_bytes)
            }
        }
    } else {
        // Handle non-successful status codes (4xx, 5xx)
        parse_as_error_response(status, &body_bytes)
    }
}

// Helper to parse an error response from Hasura
fn parse_as_error_response(status: StatusCode, body_bytes: &[u8]) -> axum::response::Response {
    match serde_json::from_slice::<HasuraErrorResponse>(body_bytes) {
        Ok(err_resp) => {
            let message = err_resp
                .errors
                .get(0)
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "An unknown error occurred".to_string());

            (
                status, // Use the original status code from upstream
                Json(ApiResponse {
                    code: status.as_u16(),
                    message,
                    data: None::<()>,
                }),
            )
                .into_response()
        }
        Err(_) => {
            // If we can't even parse the error, return the raw body as a string
            let message = String::from_utf8_lossy(body_bytes).to_string();
            (
                status,
                Json(ApiResponse {
                    code: status.as_u16(),
                    message,
                    data: None::<()>,
                }),
            )
                .into_response()
        }
    }
}
