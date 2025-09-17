
package main

import (
	"bytes"
	"encoding/json"
	"io/ioutil"
	"net/http"
	"strings"
)

// Config holds the application configuration
type Config struct {
	UpstreamURL    string   `yaml:"upstream_url"`
	InterceptPaths []string `yaml:"intercept_paths"`
}

// createProxyHandler creates the main handler for processing requests
func createProxyHandler(config *Config) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		// Check if the path should be intercepted
		if !shouldIntercept(r.URL.Path, config.InterceptPaths) {
			// If not, you might want to proxy the request as-is or return an error
			// For simplicity, we'll return an error here
			http.Error(w, "This path is not configured for interception", http.StatusNotFound)
			return
		}

		// Transform query params to GraphQL variables, which will become the request body
		variables := transformToGraphQLVars(r.URL.Query())

		reqBody, err := json.Marshal(variables)
		if err != nil {
			writeErrorResponse(w, http.StatusInternalServerError, "Failed to marshal GraphQL request")
			return
		}

		// Create a new POST request to the upstream Hasura REST endpoint
		proxyReq, err := http.NewRequest(http.MethodPost, config.UpstreamURL, bytes.NewBuffer(reqBody))
		if err != nil {
			writeErrorResponse(w, http.StatusInternalServerError, "Failed to create upstream request")
			return
		}
		proxyReq.Header.Set("Content-Type", "application/json")
		// Copy other important headers from the original request if needed
		// proxyReq.Header.Set("Authorization", r.Header.Get("Authorization"))

		// Send the request to the upstream
		client := &http.Client{}
		resp, err := client.Do(proxyReq)
		if err != nil {
			writeErrorResponse(w, http.StatusBadGateway, "Failed to reach upstream service")
			return
		}
		defer resp.Body.Close()

		// Read the upstream response body
		respBody, err := ioutil.ReadAll(resp.Body)
		if err != nil {
			writeErrorResponse(w, http.StatusInternalServerError, "Failed to read upstream response")
			return
		}

		// Process the response
		if resp.StatusCode >= 200 && resp.StatusCode < 300 {
			// Successful response
			var data interface{}
			if err := json.Unmarshal(respBody, &data); err != nil {
				writeErrorResponse(w, http.StatusInternalServerError, "Failed to parse upstream response data")
				return
			}
			// The actual data from Hasura is usually nested under a "data" key
			if hasuraData, ok := data.(map[string]interface{})["data"]; ok {
				writeSuccessResponse(w, hasuraData)
			} else {
				// If there's no "data" key, return the whole body
				writeSuccessResponse(w, data)
			}
		} else {
			// Error response
			var hasuraError HasuraError
			if err := json.Unmarshal(respBody, &hasuraError); err == nil && len(hasuraError.Errors) > 0 {
				// Use the first error message from Hasura
				writeErrorResponse(w, resp.StatusCode, hasuraError.Errors[0].Message)
			} else {
				// If parsing fails or format is unexpected, return the raw body as message
				writeErrorResponse(w, resp.StatusCode, string(respBody))
			}
		}
	}
}

func shouldIntercept(path string, interceptPaths []string) bool {
	for _, p := range interceptPaths {
		if strings.HasPrefix(path, p) {
			return true
		}
	}
	return false
}

func writeSuccessResponse(w http.ResponseWriter, data interface{}) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(http.StatusOK)
	json.NewEncoder(w).Encode(ApiResponse{
		Code:    http.StatusOK,
		Message: "success",
		Data:    data,
	})
}

func writeErrorResponse(w http.ResponseWriter, statusCode int, message string) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(statusCode)
	json.NewEncoder(w).Encode(ApiResponse{
		Code:    statusCode,
		Message: message,
	})
}
