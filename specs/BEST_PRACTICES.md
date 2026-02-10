# GBA 最佳实践

本文档汇总使用 GBA 时的推荐做法和注意事项。

## 配置

- **API 密钥**：通过环境变量 `CLAUDE_API_KEY` 或 `ANTHROPIC_API_KEY` 设置，优先于配置文件中的 `api.apiKey`。
- **项目名与分支**：可用 `GBA_PROJECT_NAME`、`GBA_DEFAULT_BRANCH` 覆盖配置文件，便于在不同环境中复用同一 config 文件。
- **配置优先级**：环境变量 > 配置文件（.gbarc / config.yml）> 默认值。校验时若 `project.name` 已设置则不可为空。

## 模板

- **格式**：支持 YAML（.yml/.yaml）、JSON（.json）、TOML（.toml），需包含 `template` 或 `prompt` 字段及可选的 `name`、`description`、`version`。
- **继承与组合**：minijinja 支持 `{% extends "base" %}`、`{% block %}`、`{% include %}`，可将通用结构放在 base 模板中，任务模板只填块内容。
- **变量**：用 `{{ var }}`；可选变量用 `{% if var %}...{% endif %}` 避免未定义报错。可用 gba-pm 的 `validate_context` 在渲染前检查必填变量。
- **模板目录**：默认从当前目录下的 `templates` 读取；可在 config 的 `project.templateDir` 中修改。`gba list` 会扫描该目录下的 .yml/.yaml/.json/.toml。

## 执行

- **单任务**：`gba run "任务描述"` 或 `gba execute "任务描述"`；加 `--stream` 可流式输出。
- **多任务顺序执行**：使用 gba-core 的 `TaskOrchestrator::run_sequence()`，支持按顺序执行与重试。
- **输出格式**：`-o json` / `--output json` 便于脚本解析；默认 Text 带彩色与进度提示。

## 错误与日志

- **详细日志**：加 `-v` / `--verbose` 开启 DEBUG 级别，便于排查执行或配置问题。
- **执行失败**：若报错与 API 相关，请检查网络与 API 密钥；CLI 会提示检查 `CLAUDE_API_KEY` 或 `ANTHROPIC_API_KEY`。

## 开发与贡献

- 提交前执行：`cargo fmt`、`cargo clippy -- -D warnings`、`cargo test`。
- 新增模板时尽量保持 `name`、`description` 一致，便于 `gba list` 与文档维护。
