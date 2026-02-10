# GBA Tool Requirements Analysis

## 问题定义

需要明确：
1. 不同场景下是否需要 Claude Code preset
2. 哪些场景需要完整工具集，哪些只需部分工具
3. 工具需求应该在哪里定义（engine、配置、模板）

## Claude Code Preset 说明

Claude Code preset 提供的能力：
- **文件操作**: Read, Write, Edit, Glob, Grep
- **命令执行**: Bash
- **任务编排**: Task（启动子 agent）
- **Git 集成**: git 操作指导
- **代码分析**: 代码结构理解、搜索

## 各任务场景分析

### 1. init - 项目初始化

**任务目标**: 创建项目结构、配置文件、更新 .gitignore

**需要的操作**:
- 创建目录: `.gba/`, `.trees/`, `specs/`, `reports/`
- 创建文件: `config.yml`
- 编辑文件: `.gitignore`, `README.md`
- Git 操作: `git commit`（可选）

**工具需求**:
- ✅ **Bash**: 创建目录（mkdir -p）
- ✅ **Write**: 创建 config.yml
- ✅ **Edit**: 更新 .gitignore 和 README.md
- ⚠️ **Read**: 可能需要读取现有配置

**Claude Code Preset**: ✅ 需要（文件操作 + shell）

**工具集**: 部分工具（Bash, Write, Edit, Read）

---

### 2. specification - 需求规格

**任务目标**: 创建功能规格文档

**需要的操作**:
- 读取项目文档（可能）
- 搜索相关代码（理解现有功能）
- 创建规格文档: `specs/{feature_name}.md`

**工具需求**:
- ✅ **Write**: 创建规格文档
- ⚠️ **Read**: 读取现有文档（可选）
- ⚠️ **Grep/Glob**: 搜索相关代码（可选）

**Claude Code Preset**: ✅ 需要（文件操作 + 代码搜索）

**工具集**: 部分工具（Write, Read, Grep, Glob）

**特点**: 主要是文档创建，代码操作较少

---

### 3. planning - 实现计划

**任务目标**: 基于规格创建实现计划

**需要的操作**:
- 读取规格文档: `specs/{feature_name}.md`
- 探索代码库结构
- 搜索相关组件
- 创建计划文档: `specs/{feature_name}-plan.md`

**工具需求**:
- ✅ **Read**: 读取规格文档
- ✅ **Glob**: 查找相关文件
- ✅ **Grep**: 搜索代码模式
- ✅ **Write**: 创建计划文档

**Claude Code Preset**: ✅ 需要（代码探索是核心）

**工具集**: 完整工具（Read, Write, Glob, Grep）

**特点**: 需要深入理解代码库

---

### 4. implementation - 代码实现

**任务目标**: 根据计划实现功能代码

**需要的操作**:
- 读取计划文档: `specs/{feature_name}-plan.md`
- 读取现有代码
- 创建新文件
- 编辑现有文件
- 运行测试: `cargo test`, `cargo clippy`
- Git 操作: `git add`, `git commit`

**工具需求**:
- ✅ **Read**: 读取计划和现有代码
- ✅ **Write**: 创建新文件
- ✅ **Edit**: 修改现有文件
- ✅ **Bash**: 运行测试和 git 命令
- ⚠️ **Grep/Glob**: 查找相关代码（可选）

**Claude Code Preset**: ✅ 需要（这是核心编码任务）

**工具集**: 完整工具（Read, Write, Edit, Bash, Grep, Glob）

**特点**: 最复杂的任务，需要所有工具

---

### 5. verification - 验证测试

**任务目标**: 验证实现质量并创建 PR

**需要的操作**:
- 读取实现代码
- 运行测试: `cargo test`, `cargo clippy`, `cargo fmt`
- 创建验证报告: `reports/{feature_name}-verification.md`
- Git 操作: `git push`
- 创建 PR: `gh pr create`

**工具需求**:
- ✅ **Read**: 读取实现代码
- ✅ **Write**: 创建验证报告
- ✅ **Bash**: 运行测试、git、gh 命令
- ⚠️ **Grep**: 检查代码模式（可选）

**Claude Code Preset**: ✅ 需要（测试和 PR 创建）

**工具集**: 完整工具（Read, Write, Bash, Grep）

**特点**: 重度依赖命令执行

---

## 工具需求总结

| 任务 | Claude Code Preset | Read | Write | Edit | Bash | Grep | Glob | 复杂度 |
|------|-------------------|------|-------|------|------|------|------|--------|
| init | ✅ | ⚠️ | ✅ | ✅ | ✅ | ❌ | ❌ | 低 |
| specification | ✅ | ⚠️ | ✅ | ❌ | ❌ | ⚠️ | ⚠️ | 低 |
| planning | ✅ | ✅ | ✅ | ❌ | ❌ | ✅ | ✅ | 中 |
| implementation | ✅ | ✅ | ✅ | ✅ | ✅ | ⚠️ | ⚠️ | 高 |
| verification | ✅ | ✅ | ✅ | ❌ | ✅ | ⚠️ | ❌ | 中 |

**图例**:
- ✅ 必需
- ⚠️ 可选
- ❌ 不需要

**结论**: 所有任务都需要 Claude Code preset，但工具需求各不相同。

## 配置方式对比

### 方案 A: 在 Engine 中硬编码

**实现方式**:
```rust
// gba-core/src/executor/mod.rs
impl AgentExecutor {
    fn get_tools_for_task(&self, kind: TaskKind) -> Vec<String> {
        match kind {
            TaskKind::Init => vec!["bash", "write", "edit", "read"],
            TaskKind::Specification => vec!["write", "read", "grep", "glob"],
            TaskKind::Planning => vec!["read", "write", "grep", "glob"],
            TaskKind::Implementation => vec!["read", "write", "edit", "bash", "grep", "glob"],
            TaskKind::Verification => vec!["read", "write", "bash", "grep"],
        }
    }
}
```

**优点**:
- ✅ 简单直接
- ✅ 类型安全
- ✅ 性能好（编译时确定）

**缺点**:
- ❌ 不灵活，修改需要重新编译
- ❌ 难以扩展新任务类型
- ❌ 用户无法自定义

**适用场景**: 工具需求固定且不会变化

---

### 方案 B: 在配置文件中定义

**实现方式**:
```yaml
# config.yml
tasks:
  init:
    preset: "claude-code"
    tools: ["bash", "write", "edit", "read"]

  specification:
    preset: "claude-code"
    tools: ["write", "read", "grep", "glob"]

  implementation:
    preset: "claude-code"
    tools: ["read", "write", "edit", "bash", "grep", "glob"]
```

**优点**:
- ✅ 灵活，无需重新编译
- ✅ 用户可以自定义
- ✅ 易于调试和调整

**缺点**:
- ❌ 配置复杂
- ❌ 可能配置错误
- ❌ 需要验证配置正确性

**适用场景**: 需要用户自定义工具集

---

### 方案 C: 在模板中定义

**实现方式**:
```yaml
# tasks/init.yml
name: init
description: Initialize GBA project structure
version: 1.0.0

# Execution requirements
execution:
  preset: "claude-code"
  tools: ["bash", "write", "edit", "read"]

prompt: |
  # Task: Initialize GBA Project
  ...
```

**优点**:
- ✅ 任务自包含（工具需求和任务定义在一起）
- ✅ 版本化（工具需求随模板版本演进）
- ✅ 易于理解（看模板就知道需要什么工具）
- ✅ 可扩展（添加新任务只需创建新模板）

**缺点**:
- ⚠️ 模板文件稍复杂
- ⚠️ 需要解析模板元数据

**适用场景**: 工具需求与任务紧密相关

---

### 方案 D: 混合方式（预设 + 自定义）

**实现方式**:
```yaml
# config.yml - 定义预设
presets:
  claude-code:
    description: "Full Claude Code preset"
    tools: ["read", "write", "edit", "bash", "grep", "glob"]

  minimal:
    description: "Minimal preset for simple tasks"
    tools: ["read", "write"]

# tasks/init.yml - 引用预设或自定义
execution:
  preset: "claude-code"  # 使用预设
  # 或者
  # tools: ["bash", "write", "edit"]  # 自定义
```

**优点**:
- ✅ 灵活且可扩展
- ✅ 支持预设和自定义
- ✅ 配置和模板分离
- ✅ 易于维护常用配置

**缺点**:
- ❌ 复杂度较高
- ❌ 需要管理预设定义

**适用场景**: 需要平衡灵活性和易用性

---

## 推荐方案

### 方案选择：C（在模板中定义）+ 默认值

**理由**:

1. **任务自包含**: 模板定义了任务的所有需求，包括工具
2. **版本化**: 工具需求随模板版本演进
3. **可扩展**: 添加新任务只需创建新模板
4. **合理默认**: 如果模板未指定，使用默认的 Claude Code preset
5. **简单明确**: 不需要在多个地方查找配置

### 实现设计

**模板结构**:
```yaml
# tasks/init.yml
name: init
description: Initialize GBA project structure
version: 1.0.0

# Execution configuration (optional)
execution:
  preset: "claude-code"  # 使用预设（可选，默认就是 claude-code）
  # 或者自定义工具列表：
  # tools: ["bash", "write", "edit", "read"]

prompt: |
  # Task: Initialize GBA Project
  ...
```

**默认行为**:
- 如果模板没有 `execution` 字段 → 使用 Claude Code 完整预设
- 如果指定 `preset: "claude-code"` → 使用 Claude Code 完整预设
- 如果指定 `tools: [...]` → 使用自定义工具列表

### Engine 实现

```rust
// gba-core/src/executor/config.rs
#[derive(Debug, Clone, Deserialize)]
pub struct ExecutionConfig {
    /// Preset name (e.g., "claude-code", "minimal")
    pub preset: Option<String>,
    /// Custom tool list (overrides preset)
    pub tools: Option<Vec<String>>,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            preset: Some("claude-code".to_string()),
            tools: None,
        }
    }
}

// gba-core/src/executor/mod.rs
impl AgentExecutor {
    pub async fn execute(&mut self, task: Task) -> Result<TaskResult> {
        // 加载模板
        let template = self.load_template(&task.kind)?;

        // 确定工具集
        let tools = self.resolve_tools(&template.execution)?;

        // 调用 Claude Agent SDK
        let response = self.agent.execute_with_tools(
            &self.system_prompt,
            &user_prompt,
            &tools,
        ).await?;

        // ...
    }

    fn resolve_tools(&self, exec_config: &Option<ExecutionConfig>) -> Result<Vec<String>> {
        match exec_config {
            // 自定义工具列表
            Some(config) if config.tools.is_some() => {
                Ok(config.tools.clone().unwrap())
            }
            // 使用预设
            Some(config) if let Some(preset) = &config.preset => {
                self.get_preset_tools(preset)
            }
            // 默认使用 Claude Code 预设
            None => {
                self.get_preset_tools("claude-code")
            }
        }
    }

    fn get_preset_tools(&self, preset: &str) -> Result<Vec<String>> {
        match preset {
            "claude-code" => Ok(vec![
                "read", "write", "edit", "bash", "grep", "glob"
            ].into_iter().map(String::from).collect()),
            "minimal" => Ok(vec![
                "read", "write"
            ].into_iter().map(String::from).collect()),
            _ => Err(Error::UnknownPreset(preset.to_string())),
        }
    }
}
```

## 各任务的具体配置建议

### init.yml
```yaml
execution:
  preset: "claude-code"
  # 实际需要: bash, write, edit, read
  # 使用完整预设以保持灵活性
```

### specification.yml
```yaml
execution:
  preset: "claude-code"
  # 实际需要: write, read, grep, glob
  # 可能需要搜索代码，使用完整预设
```

### planning.yml
```yaml
execution:
  preset: "claude-code"
  # 实际需要: read, write, grep, glob
  # 需要深入探索代码库，使用完整预设
```

### implementation.yml
```yaml
execution:
  preset: "claude-code"
  # 实际需要: read, write, edit, bash, grep, glob
  # 最复杂的任务，必须使用完整预设
```

### verification.yml
```yaml
execution:
  preset: "claude-code"
  # 实际需要: read, write, bash, grep
  # 需要运行测试和创建PR，使用完整预设
```

**结论**: 所有任务都使用 `claude-code` 预设，保持一致性和灵活性。

## 总结

### 关键决策

1. **所有任务都需要 Claude Code preset**
   - 所有任务都涉及文件操作和代码库交互
   - 使用统一的预设保持一致性

2. **工具需求定义在模板中**
   - 采用方案C：在模板中定义 execution 配置
   - 提供合理的默认值（claude-code preset）
   - 支持自定义工具列表（未来扩展）

3. **实现位置**
   - 模板元数据：定义工具需求
   - Engine 逻辑：解析和应用工具配置
   - 不在配置文件中定义（避免配置分散）

### 配置示例

**简化版（推荐）**:
```yaml
# tasks/init.yml
name: init
execution:
  preset: "claude-code"  # 可省略，默认就是这个
prompt: |
  ...
```

**自定义版（高级用户）**:
```yaml
# tasks/custom-task.yml
name: custom-task
execution:
  tools: ["read", "write"]  # 只需要读写
prompt: |
  ...
```

### 优势

- ✅ **简单**: 默认行为合理，大多数情况无需配置
- ✅ **灵活**: 支持自定义工具列表
- ✅ **自包含**: 模板定义了所有需求
- ✅ **可维护**: 工具需求随模板版本演进
- ✅ **可扩展**: 添加新任务只需创建新模板

## 下一步行动

1. **更新模板结构**
   - 在所有任务模板中添加 `execution` 字段
   - 设置为 `preset: "claude-code"`

2. **实现 Engine 逻辑**
   - 在 `gba-core` 中实现 `ExecutionConfig` 类型
   - 实现 `resolve_tools()` 方法
   - 实现预设管理

3. **更新设计文档**
   - 在 `design.md` 中添加工具配置说明
   - 更新模板结构定义

---

**文档版本**: v1.0
**创建日期**: 2026-02-09
**状态**: 待实施
