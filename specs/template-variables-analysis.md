# Template Variables Analysis

## 设计原则

1. **Convention over Configuration**: 优先使用约定而非配置
2. **Execution Engine Context**: 变量应由 execution engine 自动提供
3. **Minimal User Input**: 只要求用户提供无法推导的信息

## 变量来源分类

### 自动获取（Execution Engine 提供）

| 变量 | 来源 | 说明 |
|------|------|------|
| `project_name` | Cargo.toml 或目录名 | 项目名称 |
| `project_description` | Cargo.toml | 项目描述 |
| `default_branch` | git config 或 "main" | 默认分支 |
| `feature_name` | CLI 参数 `--feature` | 当前 feature 名称 |
| `spec_file` | 约定: `specs/{feature_name}.md` | 规格文档路径 |
| `plan_file` | 约定: `specs/{feature_name}-plan.md` | 计划文档路径 |
| `base_branch` | config.yml `project.default_branch` | PR 目标分支 |
| `feature_branch` | 约定: `feature/{feature_name}` | Feature 分支名 |

### 上下文构建（从文件读取）

| 变量 | 来源 | 说明 |
|------|------|------|
| `resume_context` | `.gba/features/{feature_name}/state.yml` | 恢复上下文 |
| `project_context` | `config.yml` | 项目配置信息 |
| `codebase_context` | 代码分析 | 代码库结构信息 |
| `current_step` | state.yml 最后任务 | 当前执行步骤 |
| `implementation_files` | state.yml `output_files` | 实现的文件列表 |

### 用户提供（唯一必需）

| 变量 | 阶段 | 说明 |
|------|------|------|
| `feature_description` | specification | 功能描述（用户输入） |

## 各模板变量优化

### init.yml

**当前设计**:
```yaml
required: [project_name]
optional: [project_description, default_branch]
```

**优化后**:
```yaml
# 所有变量由 execution engine 自动提供
# - project_name: 从 Cargo.toml 或目录名
# - project_description: 从 Cargo.toml（可选）
# - default_branch: 从 git config 或默认 "main"
```

**条件判断**: 保留 `{{#if project_description}}`

---

### specification.yml

**当前设计**:
```yaml
required: [feature_name, feature_description]
optional: [resume_context, project_context]
```

**优化后**:
```yaml
# 由 execution engine 提供：
# - feature_name: 从 CLI 参数 --feature
# - project_context: 从 config.yml 构建
# - resume_context: 从 state.yml 构建（如果存在）
#
# 由用户提供：
# - feature_description: CLI 参数 --description 或交互式输入
```

**条件判断**: 保留 `{{#if resume_context}}` 和 `{{#if project_context}}`

---

### planning.yml

**当前设计**:
```yaml
required: [feature_name, spec_path]
optional: [resume_context, project_context, codebase_context]
```

**优化后**:
```yaml
# 所有变量由 execution engine 自动提供：
# - feature_name: 从 state.yml 或 CLI
# - spec_file: 约定 specs/{feature_name}.md
# - project_context: 从 config.yml
# - codebase_context: 自动代码分析
# - resume_context: 从 state.yml（如果存在）
```

**变量重命名**: `spec_path` → `spec_file`

**条件判断**: 保留 `{{#if resume_context}}` 和 `{{#if codebase_context}}`

---

### implementation.yml

**当前设计**:
```yaml
required: [feature_name, plan_path]
optional: [resume_context, project_context, codebase_context, current_step]
```

**优化后**:
```yaml
# 所有变量由 execution engine 自动提供：
# - feature_name: 从 state.yml
# - plan_file: 约定 specs/{feature_name}-plan.md
# - project_context: 从 config.yml
# - codebase_context: 自动代码分析
# - resume_context: 从 state.yml（如果存在）
# - current_step: 从 state.yml 最后任务
```

**变量重命名**: `plan_path` → `plan_file`

**条件判断**: 保留 `{{#if resume_context}}` 和 `{{#if current_step}}`

---

### verification.yml

**当前设计**:
```yaml
required: [feature_name, implementation_path]
optional: [resume_context, project_context, test_requirements]
```

**优化后**:
```yaml
# 所有变量由 execution engine 自动提供：
# - feature_name: 从 state.yml
# - implementation_files: 从 state.yml output_files
# - spec_file: 约定 specs/{feature_name}.md
# - plan_file: 约定 specs/{feature_name}-plan.md
# - project_context: 从 config.yml
# - base_branch: 从 config.yml
# - feature_branch: 约定 feature/{feature_name}
# - resume_context: 从 state.yml（如果存在）
```

**变量重命名**: `implementation_path` → `implementation_files`（列表）

**条件判断**: 保留 `{{#if resume_context}}`

---

## Execution Engine 职责

Execution Engine 需要在调用模板前准备以下上下文：

### 1. 基础信息
```rust
struct TemplateContext {
    // 项目信息（从 Cargo.toml 和 config.yml）
    project_name: String,
    project_description: Option<String>,
    default_branch: String,

    // Feature 信息（从 CLI 和 state.yml）
    feature_name: String,
    feature_description: Option<String>,  // 仅 specification 阶段

    // 文件路径（按约定生成）
    spec_file: String,
    plan_file: String,
    base_branch: String,
    feature_branch: String,
}
```

### 2. 上下文信息
```rust
struct ExecutionContext {
    // 项目上下文（从 config.yml）
    project_context: Option<String>,

    // 代码库上下文（自动分析）
    codebase_context: Option<String>,

    // 恢复上下文（从 state.yml）
    resume_context: Option<String>,

    // 当前步骤（从 state.yml）
    current_step: Option<String>,

    // 实现文件（从 state.yml）
    implementation_files: Vec<String>,
}
```

### 3. 上下文构建逻辑

**project_context**:
```yaml
Project: {{project_name}}
Description: {{project_description}}
Default Branch: {{default_branch}}
```

**resume_context**:
```yaml
Last Task: {{last_task.kind}} - {{last_task.description}}
Status: {{last_task.status}}
Progress: {{completed_tasks}}/{{total_tasks}} tasks completed
Last Checkpoint: {{last_task.execution.last_checkpoint}}
Files Modified: {{last_task.result.output_files}}
```

**codebase_context**:
```yaml
Project Structure:
- src/: {{src_summary}}
- tests/: {{tests_summary}}
Key Components: {{key_components}}
```

## 实施建议

1. **移除模板中的 variables 声明**
2. **在模板注释中说明变量来源**
3. **Execution Engine 实现上下文构建逻辑**
4. **统一变量命名约定**
5. **保留必要的条件判断**

## 下一步

更新所有模板文件，移除 variables 声明，添加变量来源说明。
