# GBA (Generic Bot Assistant) 设计文档

## 1. 项目概述

GBA 是一个基于 Claude Agent SDK 的通用机器人助手框架，旨在提供灵活、可扩展的 AI 代理执行能力。项目采用模块化设计，将核心执行引擎、提示词管理和用户界面分离，确保各组件职责单一、易于维护。

### 1.1 设计目标

- **简洁性**: 提供精简、易用的公共接口
- **可扩展性**: 支持多种场景和提示词模板
- **可维护性**: 遵循 SOLID 原则，避免代码重复
- **现代化**: 充分利用 Rust 最新特性（async/await、trait、泛型等）

### 1.2 核心组件

- **gba-core**: 核心执行引擎
- **gba-pm**: 提示词管理器
- **gba-cli**: 命令行界面

## 2. 系统架构

### 2.1 高层架构图

```
┌─────────────────────────────────────────────────────────────┐
│                         User Layer                          │
│                                                             │
│  ┌───────────────────────────────────────────────────────┐ │
│  │                      gba-cli                          │ │
│  │  - Command parsing                                    │ │
│  │  - User interaction                                   │ │
│  │  - Output formatting                                  │ │
│  └───────────────┬───────────────────────────────────────┘ │
└──────────────────┼─────────────────────────────────────────┘
                   │
                   │ CLI Commands
                   │
┌──────────────────▼─────────────────────────────────────────┐
│                     Application Layer                       │
│                                                             │
│  ┌─────────────────────────┐    ┌─────────────────────┐   │
│  │      gba-core           │◄───┤      gba-pm         │   │
│  │                         │    │                     │   │
│  │  ┌──────────────────┐   │    │  ┌──────────────┐  │   │
│  │  │  AgentExecutor   │   │    │  │ PromptLoader │  │   │
│  │  └──────────────────┘   │    │  └──────────────┘  │   │
│  │                         │    │                     │   │
│  │  ┌──────────────────┐   │    │  ┌──────────────┐  │   │
│  │  │  TaskOrchestrator│   │    │  │ PromptRender │  │   │
│  │  └──────────────────┘   │    │  └──────────────┘  │   │
│  │                         │    │                     │   │
│  │  ┌──────────────────┐   │    │  ┌──────────────┐  │   │
│  │  │  ContextManager  │   │    │  │ PromptCache  │  │   │
│  │  └──────────────────┘   │    │  └──────────────┘  │   │
│  └─────────────┬───────────┘    └─────────────────────┘   │
└────────────────┼───────────────────────────────────────────┘
                 │
                 │ Claude Agent SDK
                 │
┌────────────────▼───────────────────────────────────────────┐
│                    External Services                        │
│                                                             │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              Claude API / Agent SDK                 │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 数据流图

```
User Input
    │
    ▼
┌─────────────┐
│  gba-cli    │  Parse command & options
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   gba-pm    │  Load & render prompt template
└──────┬──────┘
       │
       ▼
┌─────────────┐
│  gba-core   │  Execute task with Claude Agent SDK
└──────┬──────┘
       │
       ▼
┌─────────────┐
│ Claude API  │  Process request
└──────┬──────┘
       │
       ▼
┌─────────────┐
│  gba-core   │  Handle response & context
└──────┬──────┘
       │
       ▼
┌─────────────┐
│  gba-cli    │  Format & display output
└──────┬──────┘
       │
       ▼
   User Output
```

## 3. 配置和状态管理

### 3.1 配置文件 (config.yml)

#### 3.1.1 配置文件位置和作用

配置文件位于项目根目录的 `config.yml`，用于：

- **API 配置**: Claude API 密钥、模型选择、超时设置
- **项目设置**: 项目名称、描述、默认分支
- **执行配置**: 最大重试次数、并发限制、日志级别
- **模板配置**: 默认模板路径、变量定义

**为什么使用 YAML 格式？**
- 更易读，支持注释
- 层次结构清晰
- 与 state.yml 格式统一
- 广泛的工具支持

#### 3.1.2 配置文件结构

```yaml
# GBA Configuration File
project:
  name: "my-project"
  description: "Project description"
  defaultBranch: "main"

api:
  # Claude API configuration
  apiKey: "${CLAUDE_API_KEY}"  # Support environment variables
  model: "claude-sonnet-4-5"
  maxTokens: 4096
  timeout: 300

execution:
  # Execution settings
  maxRetries: 3
  concurrentTasks: 1
  logLevel: "info"
  resumeOnInterrupt: true

templates:
  # Template configuration
  templateDir: "crates/gba-pm/templates"
  defaultVariables:
    projectName: "${project.name}"
    branch: "${project.defaultBranch}"
```

### 3.2 状态文件 (state.yml)

#### 3.2.1 状态文件位置和作用

每个 feature 在 `.gba/features/<feature-name>/state.yml` 下维护状态，用于：

- **任务追踪**: 记录任务执行状态和结果
- **成本统计**: 记录 API 调用次数和成本
- **恢复机制**: 支持中断后继续执行
- **审计日志**: 记录完整的执行历史

#### 3.2.2 状态文件结构

```yaml
# Feature State File
feature:
  name: "add-user-authentication"
  description: "Add JWT-based user authentication"
  createdAt: "2026-02-09T10:00:00Z"
  updatedAt: "2026-02-09T12:30:00Z"
  status: "in_progress"  # pending, in_progress, completed, failed

tasks:
  - id: "task-001"
    kind: "specification"  # specification, planning, implementation, verification
    description: "Create authentication spec"
    status: "completed"
    createdAt: "2026-02-09T10:00:00Z"
    startedAt: "2026-02-09T10:05:00Z"
    completedAt: "2026-02-09T10:30:00Z"
    execution:
      turns: 5
      totalCost: 0.0234
      model: "claude-sonnet-4-5"
    result:
      success: true
      outputFiles:
        - "specs/authentication.md"
      prLink: null
      error: null

  - id: "task-002"
    kind: "planning"
    description: "Create implementation plan"
    status: "completed"
    createdAt: "2026-02-09T10:30:00Z"
    startedAt: "2026-02-09T10:35:00Z"
    completedAt: "2026-02-09T11:00:00Z"
    execution:
      turns: 8
      totalCost: 0.0456
      model: "claude-sonnet-4-5"
    result:
      success: true
      outputFiles:
        - "specs/auth-plan.md"
      prLink: null
      error: null

  - id: "task-003"
    kind: "implementation"
    description: "Implement JWT authentication"
    status: "in_progress"
    createdAt: "2026-02-09T11:00:00Z"
    startedAt: "2026-02-09T11:05:00Z"
    completedAt: null
    execution:
      turns: 12
      totalCost: 0.0789
      model: "claude-sonnet-4-5"
      lastCheckpoint: "2026-02-09T12:30:00Z"
    result:
      success: null
      outputFiles:
        - "src/auth/jwt.rs"
        - "src/auth/middleware.rs"
      prLink: null
      error: null

statistics:
  totalTasks: 3
  completedTasks: 2
  failedTasks: 0
  totalTurns: 25
  totalCost: 0.1479
  estimatedRemainingCost: 0.05
```
  failed_tasks: 0
  total_turns: 25
  total_cost: 0.1479
  estimated_remaining_cost: 0.05
```

### 3.3 任务类型 (Task Kinds)

GBA 支持四种任务类型，对应软件开发的完整生命周期：

1. **specification**: 需求分析和规格说明
   - 输入：用户需求描述
   - 输出：规格文档 (specs/*.md)
   - 提示词：`specification.yml`

2. **planning**: 实现计划和设计
   - 输入：规格文档
   - 输出：实现计划 (specs/*-plan.md)
   - 提示词：`planning.yml`

3. **implementation**: 代码实现
   - 输入：实现计划
   - 输出：代码文件、测试、文档
   - 提示词：`implementation.yml`

4. **verification**: 验证和测试
   - 输入：实现代码
   - 输出：测试报告、PR
   - 提示词：`verification.yml`

### 3.4 恢复机制

当 `gba run` 过程中断时，系统支持自动恢复：

1. **状态检查点**: 每个任务执行时定期保存状态到 state.yml
2. **上下文恢复**: 从 state.yml 读取上次执行的上下文
3. **提示词注入**: 在提示词中注入恢复信息，告知 Agent 继续执行
4. **幂等性保证**: 确保重复执行不会产生副作用

恢复流程：
```
gba run --feature add-auth
  │
  ▼
Check state.yml
  │
  ├─ No state → Start fresh
  │
  └─ Has state → Resume
      │
      ▼
  Load last checkpoint
      │
      ▼
  Inject resume context into prompt
      │
      ▼
  Continue execution
```

## 4. Crate 详细设计

### 3.1 gba-core: 核心执行引擎

#### 3.1.1 职责

- 封装 Claude Agent SDK 调用逻辑
- 管理任务执行生命周期
- 处理上下文和会话状态
- 提供统一的错误处理机制
- 支持异步任务执行

#### 3.1.2 核心组件

```
gba-core/
├── src/
│   ├── lib.rs              # 公共接口导出
│   ├── executor/           # 执行器模块
│   │   ├── mod.rs
│   │   ├── agent.rs        # AgentExecutor 实现
│   │   └── config.rs       # 执行配置
│   ├── orchestrator/       # 编排器模块
│   │   ├── mod.rs
│   │   └── task.rs         # TaskOrchestrator 实现
│   ├── context/            # 上下文管理
│   │   ├── mod.rs
│   │   ├── manager.rs      # ContextManager 实现
│   │   └── session.rs      # 会话状态
│   ├── error.rs            # 错误类型定义
│   └── types.rs            # 公共类型定义
└── Cargo.toml
```

#### 3.1.3 公共接口

```rust
// lib.rs - 核心公共接口

/// 代理执行器 - 核心执行引擎
pub struct AgentExecutor {
    config: ExecutorConfig,
    context_manager: ContextManager,
}

impl AgentExecutor {
    /// 创建新的执行器实例
    pub fn new(config: ExecutorConfig) -> Result<Self>;

    /// 执行单个任务
    pub async fn execute(&mut self, task: Task) -> Result<TaskResult>;

    /// 执行任务流
    pub async fn execute_stream(&mut self, task: Task) -> Result<TaskStream>;

    /// 获取当前上下文
    pub fn context(&self) -> &Context;
}

/// 执行配置
#[derive(Debug, Clone)]
pub struct ExecutorConfig {
    pub api_key: String,
    pub model: String,
    pub max_tokens: Option<usize>,
    pub temperature: Option<f32>,
}

/// 任务定义
#[derive(Debug, Clone)]
pub struct Task {
    pub prompt: String,
    pub context: Option<Context>,
    pub metadata: HashMap<String, String>,
}

/// 任务结果
#[derive(Debug)]
pub struct TaskResult {
    pub output: String,
    pub context: Context,
    pub metadata: HashMap<String, String>,
}
```

### 3.2 gba-pm: 提示词管理器

#### 3.2.1 职责

- 加载提示词模板（支持多种格式：YAML、JSON、TOML）
- 渲染提示词（变量替换、条件逻辑）
- 缓存已加载的模板
- 提供模板验证功能
- 支持模板继承和组合

#### 3.2.2 核心组件

```
gba-pm/
├── src/
│   ├── lib.rs              # 公共接口导出
│   ├── loader/             # 加载器模块
│   │   ├── mod.rs
│   │   ├── file.rs         # 文件加载器
│   │   └── registry.rs     # 模板注册表
│   ├── renderer/           # 渲染器模块
│   │   ├── mod.rs
│   │   ├── engine.rs       # 渲染引擎
│   │   └── context.rs      # 渲染上下文
│   ├── cache/              # 缓存模块
│   │   ├── mod.rs
│   │   └── memory.rs       # 内存缓存
│   ├── template.rs         # 模板定义
│   ├── error.rs            # 错误类型
│   └── types.rs            # 公共类型
└── Cargo.toml
```

#### 3.2.3 公共接口

```rust
// lib.rs - 提示词管理器公共接口

/// 提示词管理器
pub struct PromptManager {
    loader: PromptLoader,
    renderer: PromptRenderer,
    cache: PromptCache,
}

impl PromptManager {
    /// 创建新的管理器实例
    pub fn new(config: PromptConfig) -> Result<Self>;

    /// 加载提示词模板
    pub async fn load(&mut self, name: &str) -> Result<Template>;

    /// 渲染提示词
    pub fn render(&self, template: &Template, vars: &Variables) -> Result<String>;

    /// 加载并渲染（便捷方法）
    pub async fn load_and_render(&mut self, name: &str, vars: &Variables) -> Result<String>;

    /// 清除缓存
    pub fn clear_cache(&mut self);
}

/// 提示词配置
#[derive(Debug, Clone)]
pub struct PromptConfig {
    pub template_dir: PathBuf,
    pub cache_enabled: bool,
    pub default_format: TemplateFormat,
}

/// 模板定义
#[derive(Debug, Clone)]
pub struct Template {
    pub name: String,
    pub content: String,
    pub variables: Vec<String>,
    pub metadata: HashMap<String, String>,
}

/// 渲染变量
pub type Variables = HashMap<String, String>;
```

### 3.3 gba-cli: 命令行界面

#### 3.3.1 职责

- 解析命令行参数和选项
- 提供交互式用户界面
- 格式化输出结果
- 处理用户输入验证
- 提供帮助和文档

#### 3.3.2 核心组件

```
gba-cli/
├── src/
│   ├── main.rs             # 程序入口
│   ├── cli/                # CLI 模块
│   │   ├── mod.rs
│   │   ├── parser.rs       # 命令解析器
│   │   └── commands.rs     # 命令定义
│   ├── ui/                 # UI 模块
│   │   ├── mod.rs
│   │   ├── interactive.rs  # 交互式界面
│   │   └── formatter.rs    # 输出格式化
│   ├── config.rs           # 配置管理
│   └── error.rs            # 错误处理
└── Cargo.toml
```

#### 3.3.3 公共接口

```rust
// main.rs - CLI 入口

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "gba")]
#[command(about = "Generic Bot Assistant - AI-powered task executor")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Execute a task with a prompt
    Run {
        /// Prompt template name
        #[arg(short, long)]
        prompt: String,

        /// Variables for template rendering (key=value)
        #[arg(short, long)]
        vars: Vec<String>,

        /// Enable streaming output
        #[arg(short, long)]
        stream: bool,
    },

    /// List available prompt templates
    List,

    /// Interactive mode
    Interactive,
}
```

## 4. 核心流程设计

### 4.1 任务执行流程

```
┌─────────────────────────────────────────────────────────────┐
│                    Task Execution Flow                      │
└─────────────────────────────────────────────────────────────┘

User Command
    │
    ▼
┌─────────────────┐
│ CLI Parser      │  Parse args & validate
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Load Template   │  gba-pm.load(template_name)
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Render Prompt   │  gba-pm.render(template, vars)
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Create Task     │  Task::new(prompt, context)
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Execute Task    │  gba-core.execute(task)
│                 │  ┌──────────────────────┐
│                 │──┤ Call Claude SDK      │
│                 │  └──────────────────────┘
│                 │  ┌──────────────────────┐
│                 │──┤ Manage Context       │
│                 │  └──────────────────────┘
│                 │  ┌──────────────────────┐
│                 │──┤ Handle Response      │
│                 │  └──────────────────────┘
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Format Output   │  CLI formatter
└────────┬────────┘
         │
         ▼
    Display Result
```

### 4.2 提示词加载与渲染流程

```
┌─────────────────────────────────────────────────────────────┐
│              Prompt Loading & Rendering Flow                │
└─────────────────────────────────────────────────────────────┘

load_and_render(name, vars)
    │
    ▼
┌─────────────────┐
│ Check Cache     │  Is template cached?
└────────┬────────┘
         │
    ┌────┴────┐
    │         │
   Yes       No
    │         │
    │         ▼
    │    ┌─────────────────┐
    │    │ Locate File     │  Find template file
    │    └────────┬────────┘
    │             │
    │             ▼
    │    ┌─────────────────┐
    │    │ Parse Template  │  Parse YAML/JSON/TOML
    │    └────────┬────────┘
    │             │
    │             ▼
    │    ┌─────────────────┐
    │    │ Validate Schema │  Check required fields
    │    └────────┬────────┘
    │             │
    │             ▼
    │    ┌─────────────────┐
    │    │ Cache Template  │  Store in cache
    │    └────────┬────────┘
    │             │
    └─────────────┘
                  │
                  ▼
         ┌─────────────────┐
         │ Render Template │  Replace variables
         └────────┬────────┘
                  │
                  ▼
         ┌─────────────────┐
         │ Validate Output │  Check rendered result
         └────────┬────────┘
                  │
                  ▼
            Return Prompt
```

### 4.3 错误处理流程

```
┌─────────────────────────────────────────────────────────────┐
│                    Error Handling Flow                      │
└─────────────────────────────────────────────────────────────┘

Error Occurs
    │
    ▼
┌─────────────────┐
│ Classify Error  │  Determine error type
└────────┬────────┘
         │
    ┌────┴────┬────────┬────────┐
    │         │        │        │
    ▼         ▼        ▼        ▼
┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐
│Template│ │Executor│ │Network │ │Config  │
│Error   │ │Error   │ │Error   │ │Error   │
└───┬────┘ └───┬────┘ └───┬────┘ └───┬────┘
    │          │          │          │
    └──────────┴──────────┴──────────┘
                  │
                  ▼
         ┌─────────────────┐
         │ Log Error       │  Record error details
         └────────┬────────┘
                  │
                  ▼
         ┌─────────────────┐
         │ Format Message  │  User-friendly message
         └────────┬────────┘
                  │
                  ▼
         ┌─────────────────┐
         │ Return Result   │  Err(GbaError)
         └─────────────────┘
```

## 5. 技术选型

### 5.1 核心依赖

```toml
[dependencies]
# Async runtime
tokio = { version = "1.35", features = ["full"] }

# CLI framework
clap = { version = "4.4", features = ["derive"] }

# Template rendering
handlebars = "5.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_yaml = "0.9"
toml = "0.8"

# Error handling
thiserror = "1.0"
anyhow = "1.0"

# Logging
tracing = "0.1"
tracing-subscriber = "0.3"

# Claude Agent SDK
# (待确定具体依赖)
```

### 5.2 设计模式

- **Builder Pattern**: 用于配置对象构建
- **Strategy Pattern**: 支持多种模板格式和渲染策略
- **Facade Pattern**: 简化复杂子系统接口
- **Repository Pattern**: 模板加载和缓存
- **Chain of Responsibility**: 错误处理链

## 6. 开发计划

### Phase 1: 基础架构搭建 (Week 1-2)

#### 目标
建立项目基础结构，实现核心类型定义和错误处理机制。

#### 任务清单

**1.1 项目初始化**
- [x] 创建 workspace 结构
- [x] 配置 Cargo.toml 依赖
- [x] 设置 CI/CD 配置
- [x] 编写 README 和贡献指南

**1.2 gba-core 基础**
- [x] 定义核心类型 (Task, TaskResult, Context)
- [x] 实现错误类型 (GbaError)
- [x] 创建 ExecutorConfig 和 Builder
- [x] 编写单元测试

**1.3 gba-pm 基础**
- [x] 定义 Template 和 PromptConfig 类型
- [x] 实现文件加载器 (支持 YAML)
- [x] 创建基础渲染引擎
- [x] 编写单元测试

**1.4 gba-cli 基础**
- [x] 使用 clap 定义命令结构
- [x] 实现基础命令解析
- [x] 创建配置文件加载
- [x] 编写集成测试

#### 交付物
- 完整的项目结构
- 核心类型定义
- 基础测试覆盖

### Phase 2: 核心功能实现 (Week 3-4)

#### 目标
实现 Claude Agent SDK 集成和核心执行逻辑。

#### 任务清单

**2.1 Claude SDK 集成**
- [x] 研究 Claude Agent SDK API
- [x] 实现 AgentExecutor 核心逻辑
- [x] 添加异步执行支持
- [x] 实现流式输出功能
- [x] 编写集成测试

**2.2 上下文管理**
- [x] 实现 ContextManager
- [x] 添加会话状态管理
- [x] 实现上下文持久化
- [x] 编写单元测试

**2.3 提示词渲染**
- [x] 实现 Handlebars 渲染引擎
- [x] 支持变量替换
- [x] 支持条件逻辑
- [x] 添加模板验证
- [x] 编写单元测试

**2.4 缓存机制**
- [x] 实现内存缓存
- [x] 添加缓存失效策略
- [x] 实现缓存统计
- [x] 编写性能测试

#### 交付物
- 可工作的执行引擎
- 完整的提示词渲染系统
- 上下文管理功能

### Phase 3: CLI 和用户体验 (Week 5-6)

#### 目标
完善命令行界面，提供良好的用户体验。

#### 任务清单

**3.1 命令实现**
- [x] 实现 `run` 命令
- [x] 实现 `list` 命令
- [x] 实现 `interactive` 模式
- [x] 添加命令补全
- [x] 编写集成测试

**3.2 输出格式化**
- [x] 实现彩色输出
- [x] 添加进度指示器
- [x] 支持 JSON 输出格式
- [x] 实现流式输出显示
- [x] 编写 UI 测试

**3.3 配置管理**
- [x] 实现配置文件加载 (.gbarc)
- [x] 支持环境变量配置
- [x] 添加配置验证
- [x] 实现配置优先级
- [x] 编写配置测试

**3.4 错误处理优化**
- [x] 改进错误消息
- [x] 添加错误恢复建议
- [x] 实现详细日志模式
- [x] 编写错误场景测试

#### 交付物
- 完整的 CLI 工具
- 良好的用户体验
- 完善的错误处理

### Phase 4: 高级特性和优化 (Week 7-8)

#### 目标
添加高级特性，优化性能和稳定性。

#### 任务清单

**4.1 高级模板特性**
- [x] 支持模板继承
- [x] 实现模板组合
- [x] 添加 JSON/TOML 格式支持
- [x] 实现模板验证器
- [x] 编写高级特性测试

**4.2 任务编排**
- [x] 实现 TaskOrchestrator
- [x] 支持任务依赖管理
- [x] 添加并行执行支持
- [x] 实现任务重试机制
- [x] 编写编排测试

**4.3 性能优化**
- [x] 优化缓存策略
- [x] 减少内存占用
- [x] 优化异步执行
- [x] 添加性能基准测试
- [x] 编写性能报告

**4.4 文档和示例**
- [x] 编写 API 文档
- [x] 创建使用示例
- [x] 编写最佳实践指南
- [x] 创建模板库
- [ ] 录制演示视频

#### 交付物
- 完整的功能集
- 性能优化报告
- 完善的文档

## 7. 质量保证

### 7.1 测试策略

**单元测试**
- 每个模块至少 80% 代码覆盖率
- 使用 `cargo test` 运行
- 关键路径 100% 覆盖

**集成测试**
- 端到端场景测试
- 多组件协作测试
- 错误场景测试

**性能测试**
- 使用 `criterion` 进行基准测试
- 监控内存使用
- 测试并发性能

### 7.2 代码质量

- 使用 `clippy` 进行代码检查
- 使用 `rustfmt` 格式化代码
- 遵循 Rust API 设计指南
- 定期进行代码审查

## 8. 部署和发布

### 8.1 构建配置

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
```

### 8.2 发布流程

1. 版本号更新（遵循语义化版本）
2. 更新 CHANGELOG.md
3. 运行完整测试套件
4. 构建发布版本
5. 发布到 crates.io
6. 创建 GitHub Release
7. 更新文档站点

## 9. 总结

本设计文档定义了 GBA 项目的核心架构和实现计划。通过模块化设计，我们将：

- **gba-core**: 提供简洁的执行引擎接口
- **gba-pm**: 提供灵活的提示词管理能力
- **gba-cli**: 提供友好的用户交互体验

项目遵循 SOLID 原则，充分利用 Rust 的类型系统和异步特性，确保代码质量和性能。开发计划分为 4 个阶段，预计 8 周完成核心功能开发。

---

**文档版本**: v1.0
**创建日期**: 2026-02-09
**最后更新**: 2026-02-09
**状态**: 待审核

