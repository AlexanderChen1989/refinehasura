# **Kong 网关 Hasura REST 适配器：需求与设计文档**

**版本**: 1.0
**日期**: 2025-09-18

## 1. 概述

### 1.1. 项目目标

本项目旨在创建一个独立的中间件服务（Sidecar），该服务与 Kong API 网关协同工作。其核心目标是适配 Hasura 生成的 RESTful 端点，使其能够以更友好的方式处理客户端的查询请求，并标准化响应格式。

### 1.2. 问题陈述

Hasura 可以快速地从 GraphQL schema 生成 REST 端点，但在默认情况下存在两个主要问题：
1.  **复杂的过滤参数**: 对于复杂的查询（如模糊搜索、多值查询），Hasura 的 REST 端点要求在请求体（Request Body）中提供一个结构化的 JSON 对象（`where` 条件），而不支持通过简单的 URL 查询参数（如 `?name_like=test`）进行过滤。
2.  **非标准化的响应**: Hasura 的成功和失败响应结构是其特有的格式。我们希望将其统一为业务上广泛采用的标准化格式，如 `{ code, message, data }`。

此服务就是为了解决以上两个问题而设计的。

## 2. 需求分析

### 2.1. 功能性需求

| ID | 需求描述 |
| :--- | :--- |
| FR-01 | **路径拦截**: 服务必须能够根据配置，仅拦截并处理特定的 URL 路径（如 `/api/apps`）。 |
| FR-02 | **请求参数转换**: 服务必须将客户端发起的、基于 URL 的简单查询参数转换为 Hasura REST 端点接受的 JSON `variables` 对象。 |
| FR-03 | **查询规则支持**: 参数转换必须支持多种查询规则，包括精确匹配、模糊匹配 (`_like`)、多值匹配 (`_in`)、大于 (`_gt`)、小于 (`_lt`) 等。 |
| FR-04 | **分页支持**: 服务必须能够解析 `page` 和 `size` 参数，并将其转换为 Hasura 使用的 `limit` 和 `offset`。 |
| FR-05 | **请求转发**: 服务在转换完参数后，必须将请求（方法转换为 `POST`，并包含生成的 JSON body）正确地转发到上游的 Hasura REST 端点。 |
| FR-06 | **成功响应格式化**: 当上游 Hasura 返回成功响应（HTTP 2xx）时，服务必须将响应体包装成 `{ "code": 200, "message": "success", "data": <hasura_data> }` 的格式。 |
| FR-07 | **失败响应格式化**: 当上游 Hasura 返回失败响应（HTTP 4xx/5xx）时，服务必须解析其错误信息，并将其包装成 `{ "code": <status_code>, "message": "<error_message>", "data": null }` 的格式。 |

### 2.2. 非功能性需求

| ID | 需求描述 |
| :--- | :--- |
| NFR-01 | **高性能**: 服务处理请求的额外延迟应尽可能低。 |
| NFR-02 | **高可用性**: 服务应是无状态的，易于水平扩展以确保高可用性。 |
| NFR-03 | **可配置性**: 上游 Hasura 的地址和需要拦截的路径列表必须是可配置的，不能硬编码。 |
| NFR-04 | **易于部署**: 服务应易于容器化部署和维护。 |

## 3. 架构与设计

### 3.1. 设计模式

我们采用 **API 网关 Sidecar（边车）模式**。这是一个标准的微服务设计模式，用于将横切关注点（如请求转换、认证、日志记录）从核心业务服务中分离出来。

### 3.2. 系统组件

1.  **API 网关 (Kong)**: 系统的统一入口，负责接收所有客户端流量，并根据路由规则将其转发给 Sidecar 服务。
2.  **处理器服务 (Handler Service)**: 本项目的核心，一个独立的、无状态的 HTTP 服务。它接收来自 Kong 的请求，执行转换逻辑，调用上游，并格式化响应。我们提供了 Go 和 Rust 两种实现。
3.  **上游服务 (Hasura)**: 核心业务逻辑的提供者，通过其 REST 端点暴露数据。

### 3.3. 数据流

请求和响应的完整流程如下：

```
 Client
   |
   | 1. GET /api/apps?name_like=Game
   v
+-----------------+
| Kong Gateway    |
| :8000           |
+-----------------+
   |
   | 2. 转发 GET 请求
   v
+-----------------+
| Handler Service | (Go/Rust)
| :8080           |
| - 转换 URL 参数为 JSON Body
| - 转换方法为 POST
+-----------------+
   |
   | 3. POST /api/rest/apps (with JSON body)
   v
+-----------------+
| Hasura REST API |
+-----------------+
   |
   | 4. 返回 Hasura 原生响应
   v
+-----------------+
| Handler Service |
| - 格式化响应为标准结构
+-----------------+
   |
   | 5. 返回格式化后的 JSON
   v
+-----------------+
| Kong Gateway    |
+-----------------+
   |
   | 6. 返回最终响应给客户端
   v
 Client
```

### 3.4. 设计细节

#### 3.4.1. URL 参数转换约定

| 查询类型 | URL 参数约定 | Hasura GraphQL 转换 |
| :--- | :--- | :--- |
| **精确匹配** | `field=value` | `{ "field": { "_eq": "value" } }` |
| **模糊匹配** | `field_like=value` | `{ "field": { "_ilike": "%value%" } }` |
| **IN (多值)** | `field_in=val1,val2` | `{ "field": { "_in": ["val1", "val2"] } }` |
| **大于** | `field_gt=value` | `{ "field": { "_gt": value } }` |
| **小于** | `field_lt=value` | `{ "field": { "_lt": value } }` |
| **分页** | `page=1` & `size=20` | `limit: 20`, `offset: 0` |

#### 3.4.2. 配置文件 (`config.yaml`)

服务通过根目录下的 `config.yaml` 文件进行配置。

```yaml
# 上游 Hasura REST 端点的完整 URL
upstream_url: "http://your-hasura-instance/api/rest/apps"

# 需要拦截的、客户端访问的 URL 路径列表
intercept_paths:
  - "/api/apps"
  - "/api/users"
```
