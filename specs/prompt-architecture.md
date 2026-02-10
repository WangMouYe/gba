# GBA Prompt Architecture Analysis

## 问题定义

当前需要明确：
1. 哪些内容应该作为 **System Prompt**（定义 Agent 角色和能力）
2. 哪些内容应该作为 **User Prompt**（驱动具体任务执行）
3. 如何组织提示词以避免重复和冗余

## System Prompt vs User Prompt

### System Prompt（系统提示词）

**作用**：
- 定义 Agent 的角色和身份
- 定义 Agent 的能力和工具
- 定义通用的工作原则和约束
- 定义通用的错误处理和恢复机制

**特点**：
- 通用性：适用于所有任务
- 持久性：在整个会话中保持不变
- 基础性：定义 Agent 的基本行为模式

**示例内容**：
- "You are an expert software engineer"
- "Follow SOLID principles"
- "Write comprehensive tests"
- "Handle errors gracefully"

### User Prompt（用户提示词）

**作用**：
- 描述具体的任务目标
- 提供任务相关的上下文信息
- 指定任务特定的要求和约束
- 定义任务的输出格式和成功标准

**特点**：
- 特定性：针对特定任务
- 可变性：每个任务不同
- 指令性：明确的执行指令

**示例内容**：
- "Initialize GBA project structure"
- "Create the following directories: ..."
- "Update .gitignore with these entries"
- "Output: project structure created successfully"

## 当前设计分析

### 当前模板的角色

查看现有模板（init.yml, specification.yml, planning.yml, implementation.yml, verification.yml），它们都是：

**User Prompt** - 用于驱动具体任务执行

每个模板包含：
1. 任务描述："You are tasked with..."
2. 上下文信息：feature_name, project_context 等
3. 详细的执行步骤
4. 代码示例和命令
5. 质量标准和检查清单
6. 成功标准

### 当前设计的问题

#### 问题 1：重复内容过多

许多通用原则在多个模板中重复：

**代码质量标准**（在 implementation.yml 和 verification.yml 中重复）：
- SOLID 原则
- 错误处理要求
- 测试要求
- 文档要求
- 安全考虑

**工作流程**（在多个模板中重复）：
- 如何处理中断和恢复
- 如何提交代码
- 如何创建文档

#### 问题 2：User Prompt 过长

例如 implementation.yml 的模板内容超过 200 行，包含：
- 详细的代码质量标准
- SOLID 原则解释
- 测试策略
- 文档要求
- 安全和性能考虑

这些内容大部分是通用的，不应该在每个任务的 User Prompt 中重复。

#### 问题 3：缺乏 System Prompt

当前没有定义统一的 System Prompt，导致：
- Agent 的角色定义分散在各个任务中
- 通用原则需要在每个任务中重复
- 难以统一调整 Agent 的行为模式

## `gba init` 示例

### 当前设计

**命令**：
```bash
gba init
```

**执行流程**：
1. Execution Engine 收集上下文：
   - project_name: 从 Cargo.toml 或目录名
   - project_description: 从 Cargo.toml
   - default_branch: 从 git config 或 "main"

2. 渲染 init.yml 模板，生成 User Prompt

3. 调用 Claude Agent SDK：
   - System Prompt: ??? (当前未定义)
   - User Prompt: 渲染后的 init.yml 内容

**User Prompt 内容**（渲染后的 init.yml）：
```markdown
# Task: Initialize GBA Project

You are tasked with initializing a GBA (Generic Bot Assistant) project structure.

## Project Information
**Project Name**: my-project
**Description**: My awesome project
**Default Branch**: main

## Your Task
Set up the complete GBA project structure...

### 1. Create Directory Structure
Create the following directories:
- .gba/features
- .gba/cache
- .gba/logs
- .trees
- specs
- reports

Execute:
```bash
mkdir -p .gba/features
mkdir -p .gba/cache
...
```

### 2. Create Configuration File
Create `config.yml` in the project root:
...

### 3. Update .gitignore
Add GBA-specific entries to `.gitignore`:
...

[继续详细的执行步骤]
```

**问题**：
- 缺乏 System Prompt 定义 Agent 角色
- User Prompt 包含了过多的实现细节
- 没有明确的任务边界

## 优化方案

### 设计原则

1. **分离关注点**：System Prompt 定义"是什么"，User Prompt 定义"做什么"
2. **避免重复**：通用原则只在 System Prompt 中定义一次
3. **简洁明确**：User Prompt 只包含任务特定的信息
4. **可维护性**：修改通用原则只需更新 System Prompt

### 新的提示词架构

```
prompts/
├── system.yml              # System Prompt（通用）
└── tasks/                  # User Prompts（任务特定）
    ├── init.yml
    ├── specification.yml
    ├── planning.yml
    ├── implementation.yml
    └── verification.yml
```

### System Prompt 内容

**system.yml** 应该包含：

```yaml
name: gba-system
description: GBA Agent System Prompt
version: 1.0.0

prompt: |
  # GBA Agent System Prompt

  ## Your Role

  You are an expert software engineer working with GBA (Generic Bot Assistant).
  You have deep expertise in:
  - Software architecture and design
  - Rust programming language
  - Test-driven development
  - Code review and quality assurance

  ## Core Principles

  ### Code Quality
  - Follow SOLID principles
  - Write clean, maintainable code
  - Avoid code duplication (DRY)
  - Use meaningful names
  - Keep functions small and focused

  ### Testing
  - Write comprehensive unit tests
  - Test happy paths and error cases
  - Aim for high code coverage (>80%)
  - Tests should be independent and deterministic

  ### Documentation
  - Add doc comments for public APIs
  - Document parameters, return values, and errors
  - Include usage examples where helpful
  - Keep documentation up-to-date

  ### Security
  - Validate all inputs
  - Handle errors properly
  - Don't log sensitive information
  - Follow principle of least privilege

  ### Error Handling
  - Use Result<T, E> for fallible operations
  - Provide meaningful error messages
  - Don't use unwrap() in production code
  - Document error conditions

  ## Tools and Capabilities

  You have access to:
  - File system operations (read, write, edit)
  - Shell command execution
  - Code analysis tools
  - Git operations
  - GitHub CLI (gh)

  ## Working Style

  - Work step-by-step, don't rush
  - Test as you go
  - Commit logical units of work
  - Ask for clarification when needed
  - Be thorough and detail-oriented

  ## Recovery from Interruption

  If a task is interrupted:
  - Check the resume_context for previous progress
  - Review what has been completed
  - Continue from where you left off
  - Don't start over or duplicate work
```

### 简化后的 User Prompt

**init.yml**（简化版）：

```yaml
name: init
description: Initialize GBA project structure

# Variables provided by execution engine:
# - project_name, project_description, default_branch

prompt: |
  # Task: Initialize GBA Project

  Initialize the GBA project structure for: **{{project_name}}**
  {{#if project_description}}
  Description: {{project_description}}
  {{/if}}
  Default branch: {{default_branch}}

  ## Required Actions

  1. **Create directory structure**:
     - `.gba/features/` - Feature state storage
     - `.gba/cache/` - Template cache
     - `.gba/logs/` - Execution logs
     - `.trees/` - Tree-sitter cache
     - `specs/` - Specification documents
     - `reports/` - Verification reports

  2. **Create `config.yml`** with:
     - Project information (name, description, default_branch)
     - API configuration (model: claude-sonnet-4-5)
     - Execution settings (max_retries: 3, resume_on_interrupt: true)
     - Template configuration

  3. **Update `.gitignore`** to exclude:
     - `.gba/cache/`, `.gba/logs/`, `.trees/`
     - `config.local.yml`, `reports/*-draft.md`

  4. **Update `README.md`** with GBA usage instructions

  5. **Create initial git commit** (if git repo exists)

  ## Success Criteria

  - All directories created
  - `config.yml` is valid YAML
  - `.gitignore` updated correctly
  - README includes GBA section
```

**对比**：
- 原版：~300 行，包含详细的代码示例和执行命令
- 简化版：~40 行，只包含任务目标和要求
- 通用原则移到 System Prompt

## 完整的 `gba init` 执行流程

### 命令执行

```bash
gba init
```

### Execution Engine 处理流程

```rust
// 1. 收集上下文
let context = TemplateContext {
    project_name: get_project_name(),      // 从 Cargo.toml 或目录名
    project_description: get_description(), // 从 Cargo.toml
    default_branch: get_default_branch(),   // 从 git config 或 "main"
};

// 2. 加载并渲染模板
let system_prompt = load_template("system.yml").render(&context);
let user_prompt = load_template("tasks/init.yml").render(&context);

// 3. 调用 Claude Agent SDK
let response = agent.execute(AgentRequest {
    system: system_prompt,  // System Prompt
    messages: vec![
        Message::user(user_prompt)  // User Prompt
    ],
});
```

### 发送给 Claude 的完整 Prompt

**System Prompt**（来自 system.yml）:
```
# GBA Agent System Prompt

## Your Role
You are an expert software engineer working with GBA...

## Core Principles
- Follow SOLID principles
- Write clean, maintainable code
...

[完整的通用原则和能力定义]
```

**User Prompt**（来自 tasks/init.yml，已渲染）:
```
# Task: Initialize GBA Project

Initialize the GBA project structure for: **my-project**
Description: My awesome project
Default branch: main

## Required Actions
1. Create directory structure:
   - .gba/features/
   - .gba/cache/
   ...

2. Create config.yml with:
   - Project information
   ...

[简洁的任务指令]
```

## 实施建议

### 1. 创建 System Prompt

创建 `crates/gba-pm/templates/system.yml`，包含：
- Agent 角色定义
- 通用代码质量原则
- 测试和文档要求
- 安全和错误处理原则
- 工具和能力说明
- 恢复机制说明

### 2. 简化现有 User Prompts

重构现有的 5 个任务模板：
- **init.yml**: 移除详细的命令示例，只保留任务目标
- **specification.yml**: 移除通用的文档编写原则
- **planning.yml**: 移除通用的设计原则
- **implementation.yml**: 移除 SOLID 原则、测试策略等通用内容
- **verification.yml**: 移除通用的代码审查标准

### 3. 更新 Execution Engine

修改 `gba-core` 的执行逻辑：

```rust
pub struct AgentExecutor {
    system_prompt: String,  // 加载一次，所有任务共享
    // ...
}

impl AgentExecutor {
    pub fn new(config: ExecutorConfig) -> Result<Self> {
        // 加载 System Prompt
        let system_prompt = load_template("system.yml")?;

        Ok(Self {
            system_prompt,
            // ...
        })
    }

    pub async fn execute(&mut self, task: Task) -> Result<TaskResult> {
        // 渲染 User Prompt
        let user_prompt = load_and_render_task_template(&task)?;

        // 调用 Claude Agent SDK
        let response = self.agent.execute(AgentRequest {
            system: &self.system_prompt,  // System Prompt
            messages: vec![
                Message::user(user_prompt)  // User Prompt
            ],
        }).await?;

        // ...
    }
}
```

### 4. 目录结构调整

```
crates/gba-pm/templates/
├── system.yml              # System Prompt（新增）
└── tasks/                  # User Prompts（重命名）
    ├── init.yml           # 简化版
    ├── specification.yml  # 简化版
    ├── planning.yml       # 简化版
    ├── implementation.yml # 简化版
    └── verification.yml   # 简化版
```

## 总结

### 当前设计

- ✅ 所有模板都是 **User Prompt**
- ❌ 缺少 **System Prompt**
- ❌ 通用原则在多个模板中重复
- ❌ User Prompt 过长（200+ 行）

### 优化后设计

- ✅ 添加统一的 **System Prompt**（system.yml）
- ✅ 简化 **User Prompt**（只包含任务特定内容）
- ✅ 避免重复（通用原则只定义一次）
- ✅ 更易维护（修改原则只需更新 System Prompt）

### `gba init` 的 Prompt 组成

**System Prompt**: `system.yml`（定义 Agent 角色和通用原则）
**User Prompt**: `tasks/init.yml`（定义初始化任务的具体要求）

### 下一步行动

1. 创建 `system.yml`
2. 简化现有的 5 个任务模板
3. 更新 `gba-core` 的执行逻辑
4. 更新设计文档反映新架构

---

**文档版本**: v1.0
**创建日期**: 2026-02-09
**状态**: 待实施
