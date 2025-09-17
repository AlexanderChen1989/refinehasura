# **Kong 网关 Hasura REST 适配器：部署文档**

**版本**: 1.0
**日期**: 2025-09-18

## 1. 概述

本文档旨在指导用户如何部署和运行 Kong 网关 Hasura REST 适配器服务，并将其与 Kong API 网关集成。该服务将作为 Kong 的 Sidecar 运行，负责转换客户端请求参数和格式化 Hasura 响应。

## 2. 部署前置条件

在开始部署之前，请确保满足以下条件：

*   **Kong API 网关**: 已安装并运行 Kong API 网关实例。
*   **Hasura 实例**: 已安装并运行 Hasura GraphQL 引擎实例，并已配置好需要代理的 REST 端点。
*   **Docker**: 如果选择容器化部署，需要安装 Docker。
*   **Go/Rust 工具链**: 如果选择从源代码运行，需要安装相应的 Go 或 Rust 工具链。
*   **Kong Admin API 访问**: 能够访问 Kong 的 Admin API (通常在 `http://localhost:8001`)，用于配置 Kong。

## 3. 适配器服务部署

适配器服务提供了 Go 和 Rust 两种实现。推荐使用 Docker 进行容器化部署，以简化管理。

### 3.1. 配置 `config.yaml`

在部署服务之前，请务必根据您的环境修改项目根目录下的 `config.yaml` 文件：

```yaml
# 上游 Hasura REST 端点的完整 URL
# 示例: http://your-hasura-instance/api/rest/apps
upstream_url: "http://your-hasura-instance/api/rest/apps" # <-- 替换为您的 Hasura REST 端点地址

# 需要拦截的、客户端访问的 URL 路径列表
# 这些路径将由适配器服务处理
intercept_paths:
  - "/api/apps"
  - "/api/users"
```

### 3.2. 部署选项

#### 3.2.1. 选项 A: 从源代码运行 (Go)

1.  **获取代码**: 将 Go 适配器服务的代码放置到您的部署环境中。
2.  **安装依赖**: 确保 `go.mod` 中声明的依赖已下载 (`go mod tidy` 或 `go get gopkg.in/yaml.v2`)。
3.  **运行服务**:
    ```bash
    go run .
    ```
    服务将在 `8080` 端口启动。
4.  **构建可执行文件 (可选)**:
    ```bash
    go build -o go-hasura-handler
    ./go-hasura-handler
    ```

#### 3.2.2. 选项 B: 从源代码运行 (Rust)

1.  **获取代码**: 将 Rust 适配器服务的代码放置到您的部署环境中。
2.  **安装 Rust 工具链**: 确保已安装 Rust 和 Cargo。
3.  **运行服务**:
    ```bash
    cargo run --release
    ```
    `cargo` 会自动下载依赖、编译并运行服务。服务将在 `8080` 端口启动。
4.  **构建可执行文件 (可选)**:
    ```bash
    cargo build --release
    # 可执行文件位于 target/release/rust-handler
    ./target/release/rust-handler
    ```

#### 3.2.3. 选项 C: 使用 Docker 部署 (推荐)

此选项使用我们提供的 `Dockerfile` 来构建和运行 Rust 版本的适配器服务。

1.  **构建 Docker 镜像**:
    在包含 `Dockerfile` 和 `Cargo.toml` 的项目根目录下执行：
    ```bash
    docker build -t rust-hasura-handler:latest .
    ```
2.  **运行 Docker 容器**:
    ```bash
    docker run -d \
      --name rust-hasura-handler \
      -p 8080:8080 \
      -v /path/to/your/config.yaml:/config.yaml \
      rust-hasura-handler:latest
    ```
    *   `-d`: 后台运行容器。
    *   `--name`: 为容器指定一个名称。
    *   `-p 8080:8080`: 将容器的 8080 端口映射到主机的 8080 端口。
    *   `-v /path/to/your/config.yaml:/config.yaml`: **重要**，将您修改后的 `config.yaml` 文件挂载到容器内部的 `/config.yaml` 路径。请将 `/path/to/your/config.yaml` 替换为实际路径。

## 4. Kong 网关配置

适配器服务运行后，需要配置 Kong 将客户端请求路由到该服务。

1.  **创建 Kong Service**:
    创建一个 Kong Service，指向您的适配器服务（例如，如果服务运行在 `192.168.1.100` 的 `8080` 端口）:
    ```bash
    curl -i -X POST http://localhost:8001/services/ \
      --data name=hasura-handler-service \
      --data url=http://192.168.1.100:8080 # <-- 替换为您的适配器服务实际地址
    ```

2.  **创建 Kong Route**:
    为您的客户端 API 路径创建 Kong Route，并将其关联到上一步创建的 Service:
    ```bash
    curl -i -X POST http://localhost:8001/services/hasura-handler-service/routes \
      --data 'name=apps-route' \
      --data 'paths[]=/api/apps' # <-- 替换为您在 config.yaml 中配置的拦截路径
    ```
    您可以为 `config.yaml` 中 `intercept_paths` 列表里的每个路径重复此步骤，或者根据需要配置更通用的路由规则。

## 5. 验证部署

配置完成后，通过 Kong 网关访问您的 API，并观察响应。

**示例请求**:

*   **模糊查询**:
    ```bash
    curl "http://localhost:8000/api/apps?appName_like=Game"
    ```
*   **多值查询和分页**:
    ```bash
    curl "http://localhost:8000/api/apps?id_in=1,2,3&page=2&size=10"
    ```

**预期成功响应**:
```json
{
  "code": 200,
  "message": "success",
  "data": {
    "list": [
      // ... Hasura 返回的数据 ...
    ],
    "total": {
      "aggregate": {
        "count": 100
      }
    }
  }
}
```

**预期错误响应**:
```json
{
  "code": 400,
  "message": "Not-NULL violation. null value in column \"primary_domain_id\"...",
  "data": null
}
```

## 6. 维护与故障排除

*   **查看日志**: 适配器服务会将运行日志输出到标准输出。
    *   对于 Docker 容器: `docker logs rust-hasura-handler`
    *   对于 Rust 应用: 可以设置 `RUST_LOG=debug cargo run` 来获取更详细的日志。
*   **更新服务**: 停止当前运行的服务/容器，重新构建并部署新的版本。
*   **常见问题**:
    *   **Kong 返回 `502 Bad Gateway`**: 通常表示 Kong 无法连接到适配器服务。请检查适配器服务是否正在运行，以及 Kong Service 中配置的 URL 是否正确且可达。
    *   **Kong 返回 `404 Not Found`**: 检查 Kong Route 的 `paths[]` 配置是否与客户端请求的路径匹配，以及适配器服务 `config.yaml` 中的 `intercept_paths` 是否包含该路径。
    *   **适配器服务内部错误**: 查看适配器服务的日志，通常会提供更详细的错误信息，例如连接 Hasura 失败、JSON 解析错误等。
