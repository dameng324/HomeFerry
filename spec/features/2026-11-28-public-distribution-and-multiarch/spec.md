# 公开容器镜像、多架构支持与预编译发行包

**Status** Implemented

**Drafted** 2026-11-28

**Approval** On 2026-11-28，用户批准实施 P0 范围：采用 **GHCR (`ghcr.io/dameng324/homeferry`) + CNB (`docker.cnb.cool/dameng324/homeferry`)** 双端多架构发布（暂不推送 Docker Hub），补充 GitHub Releases 预编译二进制、启动局域网 IP 候选提示与 NAS 部署说明。

## 问题与范围

首次使用的用户目前面临较高的安装门槛：
1. 快速开始文档要求 Linux 与 NAS 用户先使用具备 `read:packages` 权限的 GitHub 个人访问令牌（PAT）登录 GHCR 才能拉取镜像。
2. 容器发布 workflow 目前仅构建 `linux/amd64`，覆盖不到树莓派、ARM 架构 NAS、Apple Silicon Mac Docker 等 `linux/arm64` 环境。
3. 国内家庭网络与 NAS 环境访问 `ghcr.io` 时常受限或较慢，缺少免登录可直连的国内公开镜像源。
4. 不使用 Docker 的 Windows 与 Linux 用户必须自行安装 Rust 工具链、MSVC Build Tools 和 Node.js 22 源码编译，GitHub Releases 尚未提供开箱即用的预编译可执行文件。
5. Docker Compose 配置需要用户手动查询宿主机 IPv4 地址，并同时在 `HOMEFERRY_HAP_ADDRESS` 与 `HOMEFERRY_BIND_IP` 中重复填写。

本特性覆盖公开镜像免登录拉取（GHCR + CNB）、多架构容器发布（`linux/amd64` + `linux/arm64`）、预编译 Release 二进制包以及简化的宿主机部署引导。Docker Hub、包管理器源（Homebrew、Winget、APT）与 Docker Desktop 桥接网络 mDNS 代理不在本次范围内。[部署文档](../../current/deployment.md) · [容器发布记录](../2026-11-26-container-releases/spec.md)

## 需求

1. **公开镜像与双端同步分发（GHCR + CNB）**：
   - **GHCR**：将 `ghcr.io/dameng324/homeferry` 设为公开匿名可读，从[快速开始](../../../README.md#headless-nas-such-as-flynas)和[部署文档](../../current/deployment.md#linux-docker-compose)中移除 `docker login ghcr.io` 与 PAT 令牌前置步骤。
   - **国内公开 Registry（CNB）**：在 tag 发布 workflow 中通过 `skopeo copy --all` 将多架构镜像同步推送至 `docker.cnb.cool/dameng324/homeferry`（版本 tag 与 `latest`），使用 GitHub Actions Secret 中的 `CNB_TOKEN` 完成认证，使国内用户与 NAS 无需登录即可直接 `docker pull`；并在 `compose.yml` 与 README 中提供国内源切换说明。
2. **多架构容器镜像**：扩展 tag 发布 workflow，分别在 `ubuntu-24.04`（`linux/amd64`）与 `ubuntu-24.04-arm`（`linux/arm64`）原生构建镜像并执行 Compose 冒烟测试，随后组装并校验同时包含 `linux/amd64` 与 `linux/arm64` 的多架构镜像索引。
3. **GitHub Releases 预编译二进制**：在稳定的 `vX.Y.Z` tag 发布流程中，产出内嵌 `web/dist` 前端资源的 Windows x64（`homeferry-vX.Y.Z-windows-x86_64.zip`）与 Linux（`homeferry-vX.Y.Z-linux-x86_64.tar.gz`、`homeferry-vX.Y.Z-linux-aarch64.tar.gz`）压缩包及 `SHA256SUMS.txt` 校验文件，并附带到对应 GitHub Release。
4. **简化 NAS 与局域网配置**：在未启用 HAP 或发生 `AddrNotAvailable` 绑定失败时给出探测到的私网 IPv4 候选提示（不静默自动绑定未配置地址，保留非 loopback 绑定必须启用管理员登录的安全约束）；在部署文档中补充飞牛 fnOS、群晖与 Unraid 的常用设置说明。

## 待决事项

- 可选的 `HOMEFERRY_HAP_ADDRESS=auto` 自动绑定模式留待后续评估，以免多网卡/VPN 环境下意外广播错误接口。

## 验收标准

- 本地 `web`、`cargo fmt`、`clippy`、`cargo test` 与 `cargo build --release` 全部通过。
- 推送 `vX.Y.Z` tag 后，GHCR 与 `docker.cnb.cool/dameng324/homeferry` 均发布包含 `linux/amd64` 与 `linux/arm64` 的多架构镜像，且 GitHub Release 附带 Windows x64、Linux x86_64、Linux aarch64 压缩包及 `SHA256SUMS.txt`。
- 在 `linux/amd64` 与 `linux/arm64` 主机上无需登录即可拉取 `latest` 与版本 tag。
- 快速开始与部署文档同步更新为免登录拉取、CNB 国内源用法与二进制下载指引。

## 验证记录

2026-11-28 本地验证通过：`npm test --prefix web`（14/14）、`npm run build --prefix web`、`cargo fmt --all -- --check`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、`cargo test --locked --workspace`（56/56，含新增本地私网 IPv4 候选提示测试 `tests::bind_errors_show_the_endpoint_and_corrective_setting`）、`cargo build --locked --release` 以及 `git diff --check` 与文档链接校验均已通过。已更新 [部署文档](../../current/deployment.md)、[compose.yml](../../../compose.yml) 与 [发布工作流](../../../.github/workflows/ghcr.yml)。

### 验收记录

- 2026-11-29 推送 `v0.1.7` 后，[发布任务](https://github.com/dameng324/HomeFerry/actions/runs/46261575187)通过。两个 Linux 架构均完成原生构建与 Compose 冒烟测试，CNB 同步成功，流水线自动创建了 [GitHub Release](https://github.com/dameng324/HomeFerry/releases/tag/v0.1.7)。实际下载 Windows x64、Linux x86_64、Linux aarch64 安装包，并逐一核对 `SHA256SUMS.txt`。
- 维护者将 GHCR 包设为公开后，使用无凭据的 Docker 配置分别对 GHCR 和 CNB 的 `v0.1.7`、`latest` 执行 `linux/amd64` 与 `linux/arm64` 拉取，全部成功。四个引用的多架构索引摘要均为 `sha256:4f61a23a7fa8d08025f52cbe4288cba27d88ef9f93a706ca3211c7356fa283b6`。
