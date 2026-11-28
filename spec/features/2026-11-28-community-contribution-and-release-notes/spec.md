# 社区协作模板、设备适配指南与更新日志

**Status** Draft

**Drafted** 2026-11-28

**Approval** Pending review（用户已确认：署名年份、`CHANGELOG.md` 与 GitHub 私有漏洞报告渠道按建议方案执行）。

## 问题与范围

当前仓库在 `.github/workflows/` 下已有 CI workflow，根目录也有 `LICENSE` 与 `AGENTS.md`，但面向外部社区贡献者的基础文件仍不完整：
1. 用户希望反馈未支持的米家设备时缺少结构化的 GitHub Issue 表单，尽管[兼容性矩阵](../../current/compatibility.md)已经明确定义了需要收集的信息（`model`、MIoT `revision`、缺失能力、米家/控制台/Apple 家庭差异以及脱敏诊断 ID）。
2. 外部贡献者缺少 `CONTRIBUTING.md`，不了解规范优先（spec-first）流程、本地检查命令，以及如何为新设备型号或 [appliance-models.json](../../../web/src/appliance-models.json) 编写适配与 fixture 测试。
3. 仓库缺少用于漏洞披露的 `SECURITY.md` 与记录版本演进的 `CHANGELOG.md`，`LICENSE` 版权行尚未标明具体年份与维护者署名。

本特性覆盖 Issue / PR 模板、贡献指南、安全策略、更新日志与 `LICENSE` 署名完善。自动化 PR 机器人或 CLA 工具不在本次范围内。[验证指南](../../current/validation.md) · [兼容性矩阵](../../current/compatibility.md)

## 需求

1. **Issue 与 PR 模板**：在 `.github/ISSUE_TEMPLATE/` 下新增结构化表单（中文为主、关键字段附英文术语）：
   - **设备兼容与适配请求**：引导填写小米设备 `model`、MIoT `revision`、公开实例是否存在、米家 App / HomeFerry 控制台 / Apple Home 的表现差异，以及可选的脱敏诊断 ID，并显著提示切勿粘贴 token、cookie、配对码或完整状态目录文件。
   - **Bug 反馈**：引导填写版本号、部署环境（Windows 原生 / Docker Compose / NAS 型号）、脱敏后的网络监听配置、复现步骤与脱敏诊断摘要。
   - **Pull Request 模板**：包含格式/Clippy/测试检查清单、`spec/features/` 与 `spec/current/` 同步确认，以及不含真实凭据与受限第三方代码的确认项。
2. **贡献指南（`CONTRIBUTING.md`）**：说明 `lefthook install`、本地检查命令（前端测试与构建、`cargo fmt`、`clippy`、`cargo test`）、特性规范生命周期、MIT 许可边界，以及一份简明的《如何为一个新的米家设备添加适配与 fixture 测试》操作指引。
3. **安全策略（`SECURITY.md`）**：明确受支持版本、引导通过 GitHub Private Vulnerability Reporting 提交漏洞报告（无需暴露私人邮箱），并列出安全边界（凭据泄露、管理接口鉴权绕过、HAP 配对/会话缺陷）与部署加固提醒。
4. **更新日志（`CHANGELOG.md`）与 `LICENSE` 署名**：按 Keep a Changelog 约定整理已发布的 `v0.1.x` 历史变更与 `Unreleased` 章节；将 [LICENSE](../../../LICENSE) 第 3 行更新为 `Copyright (c) 2026 Dameng and HomeFerry contributors`。

## 待决事项

- 确认 GitHub Releases 的发行说明是由 `CHANGELOG.md` 同步维护还是基于 Git 标签自动生成（并在需要时同步到 Release Workflow）。

## 验收标准

- 在 GitHub 新建 Issue 时能正确显示 Bug 反馈与设备适配请求表单，且包含明确的隐私脱敏提醒。
- 外部贡献者按 `CONTRIBUTING.md` 指引可顺利完成本地验证，并能准确找到新增 MIoT 设备适配与 fixture 测试的对应文件。
- `LICENSE` 版权行、`CHANGELOG.md`、`SECURITY.md`、`CONTRIBUTING.md` 与 `.github/` 模板中的全部相对链接有效，且通过 `git diff --check`。

## 验证记录

待审阅并实施。
