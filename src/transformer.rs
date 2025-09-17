use crate::model::{GraphQLVariables, RawQueryParams};
use serde_json::{json, Value};

const DEFAULT_PAGE: i64 = 1;
const DEFAULT_SIZE: i64 = 20;

// Transforms the raw query parameters from the client into the structured GraphQLVariables
// that will be sent to the Hasura REST endpoint.
pub fn transform_query_params(params: &RawQueryParams) -> GraphQLVariables {
    let mut conditions = vec![];

    for (key, value) in &params.0 {
        if value.is_empty() {
            continue;
        }

        let condition = match key.as_str() {
            // Skip pagination params
            "page" | "size" => None,
            // Handle specific suffixes
            k if k.ends_with("_like") => Some(json!({ k.trim_end_matches("_like"): { "_ilike": format!("%{}%", value) } })),
            k if k.ends_with("_in") => Some(json!({ k.trim_end_matches("_in"): { "_in": value.split(',').collect::<Vec<_>>() } })),
            k if k.ends_with("_gt") => Some(json!({ k.trim_end_matches("_gt"): { "_gt": value } })),
            k if k.ends_with("_lt") => Some(json!({ k.trim_end_matches("_lt"): { "_lt": value } })),
            // Default to exact match
            _ => Some(json!({ key: { "_eq": value } })),
        };

        if let Some(cond) = condition {
            conditions.push(cond);
        }
    }

    let where_clause = if conditions.is_empty() {
        json!({})
    } else {
        json!({ "_and": conditions })
    };

    let (limit, offset) = build_pagination(params);

    GraphQLVariables {
        where_clause,
        limit,
        offset,
    }
}

// Extracts page and size from query params to calculate limit and offset
fn build_pagination(params: &RawQueryParams) -> (i64, i64) {
    let page = params
        .0
        .get("page")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(DEFAULT_PAGE);

    let size = params
        .0
        .get("size")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(DEFAULT_SIZE);

    let limit = size;
    let offset = (page - 1).max(0) * size; // Ensure offset is not negative

    (limit, offset)
}
