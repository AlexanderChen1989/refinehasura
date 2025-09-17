
package main

import (
	"net/url"
	"strconv"
	"strings"
)

const (
	DefaultPage = 1
	DefaultSize = 20
)

// Convert URL query parameters to Hasura GraphQL variables
func transformToGraphQLVars(queryParams url.Values) map[string]interface{} {
	where := buildWhereClause(queryParams)
	limit, offset := buildPagination(queryParams)

	variables := map[string]interface{}{
		"limit":  limit,
		"offset": offset,
	}

	if len(where) > 0 {
		variables["where"] = map[string]interface{}{"_and": where}
	} else {
		variables["where"] = map[string]interface{}{}
	}

	return variables
}

// Build where clause from query parameters
func buildWhereClause(queryParams url.Values) []map[string]interface{} {
	conditions := make([]map[string]interface{}, 0)

	for key, values := range queryParams {
		if values == nil || len(values[0]) == 0 || key == "page" || key == "size" {
			continue
		}

		value := values[0]
		var condition map[string]interface{}

		if strings.HasSuffix(key, "_like") {
			field := strings.TrimSuffix(key, "_like")
			condition = map[string]interface{}{
				field: map[string]interface{}{"_ilike": "%" + value + "%"},
			}
		} else if strings.HasSuffix(key, "_in") {
			field := strings.TrimSuffix(key, "_in")
			condition = map[string]interface{}{
				field: map[string]interface{}{"_in": strings.Split(value, ",")},
			}
		} else if strings.HasSuffix(key, "_gt") {
			field := strings.TrimSuffix(key, "_gt")
			condition = map[string]interface{}{
				field: map[string]interface{}{"_gt": value},
			}
		} else if strings.HasSuffix(key, "_lt") {
			field := strings.TrimSuffix(key, "_lt")
			condition = map[string]interface{}{
				field: map[string]interface{}{"_lt": value},
			}
		} else {
			condition = map[string]interface{}{
				key: map[string]interface{}{"_eq": value},
			}
		}
		conditions = append(conditions, condition)
	}

	return conditions
}

// Build pagination from query parameters
func buildPagination(queryParams url.Values) (limit, offset int) {
	pageStr := queryParams.Get("page")
	page, err := strconv.Atoi(pageStr)
	if err != nil || page < 1 {
		page = DefaultPage
	}

	sizeStr := queryParams.Get("size")
	size, err := strconv.Atoi(sizeStr)
	if err != nil || size <= 0 {
		size = DefaultSize
	}

	limit = size
	offset = (page - 1) * size
	return limit, offset
}
