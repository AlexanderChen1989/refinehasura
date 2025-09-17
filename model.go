
package main

// Standard API response structure
type ApiResponse struct {
	Code    int         `json:"code"`
	Message string      `json:"message"`
	Data    interface{} `json:"data,omitempty"`
}

// Hasura error response structure
type HasuraError struct {
	Errors []struct {
		Message    string `json:"message"`
		Extensions struct {
			Path string `json:"path"`
			Code string `json:"code"`
		} `json:"extensions"`
	} `json:"errors"`
}

// The structure of the request body sent to Hasura
type GraphQLRequest struct {
	Query     string                 `json:"query"`
	Variables map[string]interface{} `json:"variables"`
}
