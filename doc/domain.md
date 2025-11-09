# Model Switch - 概念架构与领域设计

**文档作者:** @copilot & @zzy2210
**最后更新:** 2025-11-08 17:53:24 (UTC)
**目标:** 本文档定义了 `Model Switch` 项目的核心架构。它基于领域驱动设计（DDD）原则，并为 Rust 技术栈的实现提供概念指导。

---

## 1. 核心架构：双上下文模型

项目的业务天然地被划分为两个独立的职责领域，我们称之为“限界上下文”。

### 1.1 配置上下文 (Configuration Context)
*   **用途**: 为 Tauri 图形界面提供后端服务。它是一个“设计时”的管理环境，负责安全地创建、读取、更新和删除（CRUD）所有配置数据。
*   **核心关注点**: 数据的正确性、一致性，以及业务规则的严格执行。
*   **实现要点**: 此上下文将采用包含丰富业务逻辑的经典DDD模型。

### 1.2 执行上下文 (Execution Context)
*   **用途**: 高性能的 HTTP 反向代理服务器。它是一个“运行时”的执行环境，负责接收外部请求并进行实时转发。
*   **核心关注点**: 极致的低延迟、高吞吐量和高可用性。
*   **实现要点**: 此上下文将采用一个为高速查询而优化的、扁平化的只读模型。

---

## 2. 数据同步策略：共享数据库

两个上下文通过共享同一个数据库（例如 SQLite）来同步数据，并遵循以下权限和加载策略：

*   **配置上下文**: 拥有对数据库的**读写权限**。它是唯一可以修改数据的实体。
*   **执行上下文**: 拥有对数据库的**只读权限**。它仅在**服务启动时**从数据库一次性加载所有配置，并在内存中构建一个用于极速查找的只读路由表。在服务运行期间，它不再访问数据库。

---

## 3. 配置上下文：领域模型详解

### 聚合一: `Provider` 聚合

#### **聚合根 (Aggregate Root): `Provider` (服务商)**
*   **描述**: 代表一个AI服务提供商，是其所有相关资源（模型、Token）的管理者和保护者。所有修改都必须通过它。
*   **字段 (Fields)**:
    *   id: uuid
    *   name: string
    *   endpoint: string
    *   api_type: enum(Anthropic, OpenAI, ...)
    *   default_use: bool
    *   models: (内部持有一组 `ProviderModel` 实体)
    *   tokens: (内部持有一组 `ProviderToken` 实体)
*   **行为 (Behaviors)**:
    *   创建新的服务商实例 (需校验名称等合法性)
    *   更新服务商的基本信息
    *   将服务商标记为默认
    *   为服务商添加一个新模型 (需校验模型名是否重复)
    *   从服务商中移除一个模型
    *   为服务商添加一个新Token

#### **内部实体 (Internal Entity): `ProviderModel` (服务商模型)**
*   **描述**: 某个服务商可提供的具体模型。其生命周期完全由 `Provider` 聚合根控制。
*   **字段 (Fields)**:
    *   id: uuid
    *   provider_id: uuid
    *   model_name: string

#### **内部实体 (Internal Entity): `ProviderToken` (服务商Token)**
*   **描述**: 某个服务商的认证凭证。其生命周期完全由 `Provider` 聚合根控制。
*   **字段 (Fields)**:
    *   id: uuid
    *   provider_id: uuid
    *   token: string

#### **仓储接口 (Repository Trait): `ProviderRepo`**
*   **描述**: 定义了如何管理 `Provider` 聚合的集合，将领域逻辑与数据持久化分离。
*   **行为 (Behaviors)**:
    *   保存一个 `Provider` 聚合的全部状态
    *   按ID查找一个完整的 `Provider` 聚合
    *   获取所有 `Provider` 的列表
    *   按类型查询 `Provider` 列表
    *   删除一个 `Provider` 聚合

---

### 聚合二: `Route` 聚合

#### **聚合根 (Aggregate Root): `Route` (路由映射)**
*   **描述**: 一条独立的、从用户请求模型到具体服务商模型的映射规则。
*   **字段 (Fields)**:
    *   id: uuid
    *   model_name: string (用户请求的模型名称)
    *   provider_model_id: uuid (转换后的模型ID)
    *   api_type: enum(Anthropic, OpenAI, ...)
*   **行为 (Behaviors)**:
    *   创建新的路由实例
    *   更新路由的映射目标

#### **仓储接口 (Repository Trait): `RouteRepo`**
*   **描述**: 定义了如何管理 `Route` 聚合的集合。
*   **行为 (Behaviors)**: 保存、按ID查找、查询列表、删除等。

---

## 4. 执行上下文：高性能读模型详解

### **只读模型: `RoutingTable` (内存路由表)**
*   **描述**: 一个在服务启动时构建的、用于极速查找的内存数据结构。它是完全只读的。
*   **内部结构**:
    *   一个 **查找表 (Lookup Table)**:
        *   键 (Key): 由用户请求的 `model_name` 和 `api_type` 组合而成的唯一字符串 (例如: "gpt-4_openai")。
        *   值 (Value): 一个扁平化的 `RoutingTarget` 结构。
    *   一个可选的 **默认目标 (Default Target)**: 当在查找表中找不到任何匹配项时，使用的默认 `RoutingTarget`。

### **只读数据结构: `RoutingTarget` (转发目标)**
*   **描述**: 一个扁平化的、包含了所有转发所需信息的只读结构。
*   **字段 (Fields)**:
    *   final_endpoint: string (最终要请求的地址)
    *   authorization_token: string (最终要替换的Header认证信息)
    *   final_model_name: string (最终要替换到请求体里的模型名)

### **代理服务器的核心转发逻辑**
1.  从收到的HTTP请求中解析出 `model_name` 和 `api_type`。
2.  使用这两个值作为键，在内存中的 `RoutingTable` 里进行一次哈希查找。
3.  如果找到匹配的 `RoutingTarget`，则使用其中的信息来修改原始请求（更改Endpoint、Header、Body）。
4.  如果未找到，则使用默认的 `RoutingTarget`（如果存在）。
5.  将修改后的请求转发出去。


## 5. 应用层 (Application Layer) 用例示例 

因为我是go开发 所以还是用go来提醒自己

应用层通过`UseCase`来编排领域对象和仓储，以完成一个完整的业务流程。

**文件**: `internal/biz/provider_usecase.go`

```go
// ProviderUseCase 封装了所有 Provider 相关的业务用例
type ProviderUseCase struct {
	repo biz.ProviderRepo // 持有仓储的接口
}

// NewProviderUseCase 是 UseCase 的构造函数 (用于依赖注入)
func NewProviderUseCase(repo biz.ProviderRepo) *ProviderUseCase {
    return &ProviderUseCase{repo: repo}
}

// ListProvidersUseCase 是一个具体的用例：获取服务商列表
func (uc *ProviderUseCase) ListProviders(ctx context.Context) ([]*biz.Provider, error) {
    // 1. 编排步骤：调用仓储接口来完成查询任务。
    // 2. UseCase 不关心 SQL 如何编写，只信赖接口的承诺。
    return uc.repo.ListAll(ctx)
}

// AddModelToProviderUseCase 是另一个用例：为服务商添加模型
func (uc *ProviderUseCase) AddModelToProvider(ctx context.Context, providerID uuid.UUID, modelName string) (*biz.Provider, error) {
    // 1. 编排步骤一：通过仓储获取聚合根
    provider, err := uc.repo.FindByID(ctx, providerID)
    if err != nil {
        return nil, err
    }
    
    // 2. 编排步骤二：调用聚合根的方法来执行核心业务逻辑
    //    所有业务规则都在 AddModel 方法内部被保护。
    if err := provider.AddModel(modelName); err != nil {
        return nil, err
    }
    
    // 3. 编排步骤三：持久化被修改后的整个聚合
    return uc.repo.Save(ctx, provider)
}

```