# HomeFerry Agent 指南

HomeFerry 是一个将米家（Xiaomi Home）设备桥接到 Apple Home 的独立 Rust 服务。保持运行时轻量，仅交付单一服务可执行文件。技术栈使用 Tokio、Axum、Serde 与 Tracing，在对应特性需要时引入 Reqwest、Rumqttc 以及 React/TypeScript/Vite/Tailwind。使用嵌入式存储，并为 Docker 部署做好规划，无需依赖外部数据库。

- `src/` 存放主服务代码。随着模块演进，将 Xiaomi 传输层、MIoT 解析、设备注册表（device registry）、HomeKit 与管理端保持在清晰的模块边界内，避免过早拆分 crate 与过度抽象。
- `experiments/` 存放隔离的技术验证（probe），不要把实验依赖引入主服务构建。`docs/` 存放运维指南与路线图，`spec/research/` 存放调研证据。
- 代码标识符使用英文；仓库中的 `spec/`、`docs/`、代码注释以及面向用户的开发讨论等均使用简体中文编写，遇到专业词汇可使用英文（如 `README.en.md` 等显式多语言对外文档除外）。

## 规范与交付

开展工作前请先阅读[规范指南](spec/README.md)，再查阅受影响的[当前系统契约](spec/current/README.md)与特性记录。本仓库以 `spec/` 作为规范根目录。

- 凡涉及新功能，或对公开行为、兼容性、恢复机制的变更，应在实现前写入 `spec/features/YYYY-MM-DD-short-name/spec.md`，记录范围、验收标准与待决事项（open decisions）。状态使用 `Draft`、`Approved`、`Implemented` 或 `Superseded`。当用户明确要求实现时，即视为批准其声明的范围；需记录批准日期、批准范围与未决事项。
- 如需调整已批准的范围或外部行为，须先更新对应特性规范并与用户确认；已批准范围内的常规实现细节可直接推进。
- 测试完成后，先将已验证的行为更新到 `spec/current/`，再将特性标记为 `Implemented`。历史证据保留在特性目录中；将特性标记为 `Superseded` 时需注明替代方案。若发现代码与规范不一致，需显式梳理并解决。

每完成一项任务后，必须在汇报完成前创建一个包含该任务变更的 Git commit，并保持提交范围聚焦于当前任务。

## 许可与安全

- HomeFerry 源码基于 MIT 协议发布。引入第三方代码和数据时，必须在精确 revision 上核验其许可证并保留所需声明。个人账号云端客户端的设计可参考小米官方集成；严禁将受限的小米集成代码以及 v0.7.37 之后项目自有的 `mihome-pc-unofficial` 代码引入 HomeFerry。
- 将 API 权限与源码许可证区分看待。仅使用经用户同意的账号验证独立二维码登录流程；遵守授权范围（scope）、MFA、访问控制、TLS 与限流要求。若后续面向公开分发，需重新评估商业 API 条款。
- 由 HomeFerry 自行实现并维护 HAP accessory server 与桥接身份模型。可参考 `hap-rs` 与 `homecore-hap` 的设计，密码学原语使用持续维护的成熟库。
- 严禁将凭据、密钥与家庭隐私数据写入日志、测试 fixture 或 Git。未鉴权的管理接口必须绑定到 loopback；未来若支持远程管理，必须先具备身份认证与传输安全保护。
- 对超时、队列与重试设置明确边界；显式处理优雅停机、离线设备与过期状态（stale state）；在服务重启和拓扑变更时保持已建立的 HomeKit 身份标识不变。

## 检查与验证

本地开发与验证使用原生 Windows，CI 同时验证 Windows 与 Linux。生产环境控制台仅连接真实账号；自动化测试中的模拟供应商数据必须严格隔离。

每个克隆仓库只需执行一次 `lefthook install`，其 pre-commit hook 会检查主服务与隔离 HAP probe 的 Rust 代码格式。

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

协议与设备映射测试应使用合成 fixture 与本地 mock server；真实硬件与实网账号的验收记录需与自动化测试结果分开保存。纯文档变更请检查链接有效性并执行 `git diff --check`。验证范围与历史证据详见[验证指南](spec/current/validation.md)。
