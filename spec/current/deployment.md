# 部署指南

## 原生可执行文件（Windows 与 Linux）

在 GitHub Releases 页面可直接下载对应平台的预编译压缩包（`homeferry-vX.Y.Z-windows-x86_64.zip`、`homeferry-vX.Y.Z-linux-x86_64.tar.gz`、`homeferry-vX.Y.Z-linux-aarch64.tar.gz`），校验 `SHA256SUMS.txt` 后解压即可直接运行，无需安装 Rust、Node.js、Python 或外部数据库。

如需在 Windows 上从源码构建：先执行 `npm ci --prefix web`、`npm run build --prefix web`，再执行 `cargo build --locked --release`。运行 `target\release\homeferry.exe` 后打开本地[控制台](dashboard.md)。程序可在干净的状态目录下直接完成小米扫码登录；如需在局域网启用原生 HAP 桥接，请设置 `HOMEFERRY_HAP_ADDRESS`。[HomeKit 配置](homekit-bridge.md) · [验收清单](../../docs/mvp-testing.md)

<a id="linux-docker-compose"></a>
## Linux Docker Compose

在 `linux/amd64` 或 `linux/arm64` 主机上下载 [compose.yml](../../compose.yml)，并参考[容器快速开始](../../README.md#linux-with-docker-compose)。镜像公开托管于 GHCR（`ghcr.io/dameng324/homeferry`）与国内 CNB（`docker.cnb.cool/dameng324/homeferry`），**无需登录即可直接拉取**。

容器以非 root 用户 UID/GID `10001:10001` 运行，Docker 会自动在 `/state` 初始化私有命名卷。升级或迁移时请保留同一 Compose 项目名称与状态卷。如需锁定版本，可将 `compose.yml` 中的 `image` 改为指定版本标签（如 `ghcr.io/dameng324/homeferry:v0.1.7` 或 `docker.cnb.cool/dameng324/homeferry:v0.1.7`）。

`network_mode: host` 允许在所选网卡接口上进行 HomeKit mDNS 发现。请确保宿主机防火墙放行 UDP `5353`（mDNS）与配置的 HAP TCP 端口（默认 `51826`），并保证 iPhone 与宿主机处于同一受信任局域网内。

<a id="nas-dashboard-access"></a>
### NAS 控制台访问

将控制台绑定地址设为 NAS 在受信任局域网接口上的 IPv4 地址。在 `compose.yml` 的 `services.homeferry.environment` 中按实际环境配置以下参数：

```yaml
HOMEFERRY_BIND_IP: "192.168.1.50"
HOMEFERRY_PORT: "8080"
HOMEFERRY_ADMIN_USER: "admin"
HOMEFERRY_ADMIN_PASSWORD: "${HOMEFERRY_ADMIN_PASSWORD:?set a private dashboard password}"
```

在部署环境中提供管理员密码（或直接替换为本地私密字符串），执行 `docker compose up -d --wait`。随后在同一局域网内的电脑浏览器打开 `http://192.168.1.50:8080/` 并登录。控制台登录态会保存在当前浏览器中。由于管理接口采用明文 HTTP，请务必仅在受信任的局域网内使用，切勿直接暴露到公网。

若使用默认的 `127.0.0.1` loopback 监听，可在宿主机本地访问 `http://127.0.0.1:8080/`，或通过 SSH 端口转发访问：`ssh -N -L 8080:127.0.0.1:8080 user@linux-host`。Docker 健康检查会自动适配所配置的端口和登录挑战（启用登录时预期返回 `401`）。

若浏览器无法打开控制台，请检查 `docker compose logs homeferry`、确认 `HOMEFERRY_BIND_IP` 属于当前宿主机且端口未被防火墙拦截。若控制台可打开但 iPhone 无法发现桥接器，请核对 iPhone 是否与 `HOMEFERRY_HAP_ADDRESS` 处于同一子网、`network_mode: host` 是否生效、以及 UDP `5353` 与 HAP TCP 端口是否放行。[平台与网络兼容性](compatibility.md#platforms-and-network)

### 常见 NAS 平台配置提示

| 平台 | 推荐配置要点 |
| --- | --- |
| **飞牛 NAS（fnOS）** | 在 Docker Compose 应用中直接导入 [compose.yml](../../compose.yml)，国内环境建议将 `image` 改为 `docker.cnb.cool/dameng324/homeferry:latest`；通过控制台或 `ip -4 addr` 查看局域网 IP 后同时填入 `HOMEFERRY_HAP_ADDRESS` 与 `HOMEFERRY_BIND_IP`，保持 `network_mode: host`。 |
| **群晖（Synology DSM）** | 在 Container Manager 中创建项目时选择“使用现有 docker-compose.yml”或粘贴配置；网络模式必须选择 **Host（与 Docker Host 相同网络）**；如 DSM 自身占用特定端口需调整 `HOMEFERRY_PORT`，并在群晖防火墙放行 UDP `5353` 与 `51826/tcp`。 |
| **Unraid** | 可通过 Compose Manager 插件部署 [compose.yml](../../compose.yml)，或在模板中将 Network Type 设为 **Host**、将宿主机目录挂载到 `/state`（注意提前赋予 UID/GID `10001:10001` 读写权限，或显式配置容器 `user`）。 |

<a id="environment-settings"></a>
### 环境变量说明

在 `compose.yml` 的 `services.homeferry.environment` 下配置环境变量（原生可执行文件读取完全相同的环境变量）：

| 变量 | 说明 |
| --- | --- |
| `HOMEFERRY_HAP_ADDRESS` | 启用 HomeKit 桥接并指定宿主机局域网 IPv4 地址（Linux 可用 `ip -4 addr` 查看）。 |
| `HOMEFERRY_HAP_PORT` | HomeKit TCP 端口，默认 `51826`；测试时可设为 `0` 使用临时端口。 |
| `HOMEFERRY_BIND_IP` | Web 控制台监听 IPv4 地址，默认 `127.0.0.1`；绑定非 loopback 地址时必须同时设置管理员账号密码。 |
| `HOMEFERRY_PORT` | Web 控制台 HTTP 端口，默认 `8080`。 |
| `HOMEFERRY_ADMIN_USER` | 控制台登录用户名，默认未启用；需为 1–64 个不含空格和冒号的可打印 ASCII 字符。 |
| `HOMEFERRY_ADMIN_PASSWORD` | 控制台登录密码，默认未启用；需为 1–256 字节不含控制字符的非空文本。 |
| `HOMEFERRY_STATE_DIR` | 状态存储目录，容器内默认为 `/state`，原生可执行文件默认为当前工作目录下的 `data`。 |
| `RUST_LOG` | 日志过滤级别，默认 `info`（排查问题可用 `homeferry=debug`）。 |

更多高级 HAP 选项（mDNS 开关、合成测试开关、MIoT 规格接口覆写、显式配对码等）请见 [HomeKit 高级配置](homekit-bridge.md#advanced-settings)。

当监听绑定失败时，报错信息会明确指出监听器名称、目标 IP/端口以及对应的环境变量；若为 `Cannot assign requested address`，服务还会尝试附带检测到的本机默认出站私网 IPv4 作为候选提示。当出现 `Address already in use` 时请释放占用端口或修改端口变量。

如需从本地源码构建镜像，可执行 `docker build -t homeferry:local .`，并将 `compose.yml` 中的 `image` 改为 `homeferry:local`。

<a id="local-preview-images"></a>
### 本地预览镜像构建

Dockerfile 通过 BuildKit cache mount 保留 npm 下载缓存、Cargo 依赖与对应架构的 release 编译产物。首次构建会填充缓存，后续使用同一构建器即可增量复用。可通过 `--build-arg HOMEFERRY_BUILD_VERSION=0.1.7-preview.1` 标记预览版本号（会显示在启动日志与控制台侧边栏中，不会改变 HomeKit 固件版本号）。

### 从旧版绑定挂载迁移

先在原项目目录执行 `docker compose down` 停止旧服务并备份 `data/state`。在新 `compose.yml` 中将 `homeferry-state:/state` 替换为 `./data/state:/state`，移除顶层 `volumes` 声明，并在 `homeferry` 服务下添加 `user: "1000:1000"`（匹配宿主机 `data/state` 的实际属主 UID/GID）。设置好 `HOMEFERRY_HAP_ADDRESS` 后启动即可保留原有小米会话、HomeKit 身份与配对关系。[HomeKit 高级配置](homekit-bridge.md#advanced-settings)

<a id="container-releases"></a>
## 容器与发行包发布

推送与 `Cargo.toml` 版本一致的 `vX.Y.Z` Git 标签即可触发 [发布工作流](../../.github/workflows/ghcr.yml)：

1. 分别在 `ubuntu-24.04`（`linux/amd64`）与 `ubuntu-24.04-arm`（`linux/arm64`）原生构建容器镜像并运行 Compose 冒烟测试。
2. 构建并打包 Windows x64 与 Linux（`x86_64`、`aarch64`）的单文件可执行压缩包。
3. 将多架构镜像的版本标签与 `latest` 发布到 GHCR，校验平台和索引摘要后，用 `skopeo copy --all` 同步到 CNB。GHCR 使用 `GITHUB_TOKEN`，CNB 使用 `CNB_TOKEN`。GHCR 镜像包的公开可见性在包设置中管理。
4. 镜像同步成功后，生成 `SHA256SUMS.txt`，自动创建 GitHub Release 并附上三个安装包与校验文件。同一标签已有 Release 时，流水线更新附件。

[`v0.1.7` 发布](https://github.com/dameng324/HomeFerry/releases/tag/v0.1.7)已验证上述流程及双源免登录拉取。[发布任务](https://github.com/dameng324/HomeFerry/actions/runs/46261575187) · [验收记录](../features/2026-11-28-public-distribution-and-multiarch/spec.md#验收记录)

## 备份与恢复

创建备份前请先停止服务。`homeferry backup <directory>` 会复制私有小米会话数据库与 HomeKit 数据库（含已勾选设备、桥接身份、配件 ID 与配对记录），请务必将备份文件保存在安全私密的位置：

```sh
docker compose stop homeferry
docker compose run --rm --no-deps -v "$PWD/private-backups:/backups" homeferry backup /backups/bridge
```

可使用 `homeferry inspect-backup <directory>` 校验备份格式、数据库可读性与文件校验和。在新主机恢复时，将 `HOMEFERRY_STATE_DIR` 指向一个**不存在的新子目录**并执行确认恢复：

```sh
docker compose run --rm --no-deps -v "$PWD/private-backups:/backups:ro" homeferry restore /backups/bridge --confirm
```

日常镜像升级只需保留原有状态卷并更新镜像标签即可。恢复后请仅启动一个实例，并在 Apple 家庭中确认原有配件与自动化正常响应后再下线旧实例。若小米会话需要重新授权，在控制台使用同一账号和地区扫码即可保留原有配件映射。[账号重新授权](authentication.md#reauthorization)
