# 公开容器镜像、多架构支持与预编译发行包

**Status** Draft

**Drafted** 2026-11-28

**Approval** Pending review.

## 问题与范围

首次使用的用户目前面临较高的安装门槛：
1. 快速开始文档要求 Linux 与 NAS 用户先使用具备 `read:packages` 权限的 GitHub 个人访问令牌（PAT）登录 GHCR 才能拉取镜像。
2. 容器发布 workflow 目前仅构建 `linux/amd64`，覆盖不到树莓派、ARM 架构 NAS、Apple Silicon Mac Docker 等 `linux/arm64` 环境。
3. 不使用 Docker 的 Windows 与 Linux 用户必须自行安装 Rust 工具链、MSVC Build Tools 和 Node.js 22 源码编译，GitHub Releases 尚未提供开箱即用的预编译可执行文件。
4. Docker Compose 配置需要用户手动查询宿主机 IPv4 地址，并同时在 `HOMEFERRY_HAP_ADDRESS` 与 `HOMEFERRY_BIND_IP` 中重复填写。

本特性覆盖公开镜像免登录拉取、多架构容器发布、预编译 Release 二进制包以及简化的宿主机部署引导。包管理器源（Homebrew、Winget、APT）与 Docker Desktop 桥接网络 mDNS 代理不在本次范围内。[部署文档](../../current/deployment.md) · [容器发布记录](../2026-11-26-container-releases/spec.md)

## 需求

1. **公开 GHCR 镜像**：将 `ghcr.io/<owner>/homeferry` 设为公开匿名可读，并从[快速开始](../../../README.md#headless-nas-such-as-flynas)和[部署文档](../../current/deployment.md#linux-docker-compose)中移除 `docker login ghcr.io` 与 PAT 令牌前置步骤。
2. **多架构容器镜像**：扩展 tag 发布 workflow，构建并推送同时包含 `linux/amd64` 与 `linux/arm64` 的多架构 OCI manifest，保留现有的非 root 运行用户（`10001:10001`）、`/state` 权限、健康检查与 `linux/amd64` Compose 冒烟测试（在 runner 或 QEMU 可用时补充 `linux/arm64` 验证）。
3. **GitHub Releases 预编译二进制**：在稳定的 `vX.Y.Z` tag 发布流程中，产出内嵌 `web/dist` 前端资源的 Windows x64（`homeferry-windows-x86_64.zip`）与 Linux（`x86_64`、`aarch64` `.tar.gz`）压缩包及 SHA-256 校验文件，并附带到对应 GitHub Release。
4. **简化 NAS 与局域网配置**：评估可选的网卡名或私网 IPv4 自动识别（或在未配置 `HOMEFERRY_HAP_ADDRESS` / `HOMEFERRY_BIND_IP` 时给出更清晰的启动候选提示），同时保留显式 IP 覆盖以及“非 loopback 绑定必须启用管理员登录”的安全约束；补充常见 NAS 平台（如飞牛 fnOS、群晖、Unraid）的实测部署说明。

## 待决事项

- 确定 `linux/arm64` 构建采用 GitHub 原生 ARM64 runner（`ubuntu-24.04-arm`）还是交叉编译 / QEMU，权衡构建耗时与缓存命中率。
- 确定 Linux 预编译发行包采用 `gnu` 还是 `musl` target，以兼顾不同发行版的兼容性。
- 确定可选局域网 IP 自动探测的边界规则，避免多网卡或 VPN 环境下意外通过 mDNS 广播非预期的接口地址。

## 验收标准

- 在 `linux/amd64` 与 `linux/arm64` 主机上无需登录即可执行 `docker compose pull` 拉取 `ghcr.io/dameng324/homeferry:latest` 与版本 tag。
- 推送 `vX.Y.Z` tag 后，GitHub Release 自动附带 Windows x64、Linux x86_64 与 Linux aarch64 压缩包及校验文件，且均内嵌前端资源。
- 目标机器无需安装 Rust 或 Node.js，直接启动下载的 Windows 或 Linux 可执行文件即可打开控制台。
- 快速开始文档同步更新为免登录拉取与二进制下载指引。

## 验证记录

待审阅并实施。
