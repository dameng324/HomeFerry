<h1 align="center">HomeFerry</h1>
<p align="center">用独立的 Rust 服务，将米家（Xiaomi Home）设备轻量桥接到 Apple Home。</p>

<p align="center">
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml"><img alt="Windows and Linux CI" src="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml/badge.svg"></a>
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml"><img alt="Release and container publish" src="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-137a6e"></a>
</p>

<p align="center">
  简体中文 · <a href="README.en.md">English</a>
</p>

<p align="center">
  <a href="#快速开始">快速开始</a> · <a href="#为什么选择-homeferry">为什么选择 HomeFerry</a> · <a href="#设备支持">设备支持</a> · <a href="#安全与隐私设计">安全与隐私</a> · <a href="spec/current/deployment.md">部署文档</a>
</p>

## HomeFerry 能做什么

- 在本机控制台进入 **连接设置**，通过米家 App 扫描官方二维码授权，安全加载家庭、房间与设备清单。
- 在 **设备** 页面直接控制已支持的设备，勾选 **加入桥接** 即可在展开的 **Apple 家庭配件预览** 中查看可暴露给 HomeKit 的具体能力。
- 在局域网内配对原生 HomeKit IP 桥接器（于 **连接设置 → Apple 家庭桥接 → 显示配对二维码** 扫码添加）。所有配件身份与配对密钥均持久化保存在私有状态目录中，升级重启不丢失 Apple 家庭房间与自动化配置。

```mermaid
flowchart LR
    Xiaomi["米家 (Xiaomi Home)"] <-->|"区域签名请求"| Ferry["HomeFerry"]
    Ferry <-->|"原生 HomeKit IP"| Apple["Apple Home"]
    Browser["本地 Web 控制台"] <-->|"Loopback HTTP"| Ferry
```

> 界面展示截图将在整理脱敏后补充；当前控制台 Web 界面与操作向导均为简体中文。

## 为什么选择 HomeFerry

如果你只想把米家设备稳定、轻量地接入 Apple Home，而不想为了桥接去维护整套重量级智能家居平台：

| 对比维度 | HomeFerry | Home Assistant (`xiaomi_miot`) | Homebridge |
| --- | --- | --- | --- |
| **运行时与体积** | 单一 Rust 二进制文件，内嵌前端，内存占用极低 | Python 生态 + 众多组件依赖 | Node.js 运行时 + 第三方插件 |
| **外部依赖** | 零外部数据库（内置 `redb`），无需 Python / Node.js | 需持久化配置与记录库 | 需维护 npm 插件与 JSON 配置 |
| **上手方式** | **总览** 页内置 **首次桥接** 向导，扫码即可配对 | 需学习集成配置、实体与 HomeKit Bridge 规则 | 需搜索插件、抓 token 或手动调试配置 |
| **安全边界** | 默认仅监听 `127.0.0.1`，不触碰小米账密 | 功能全面但配置面较大 | 依赖各自插件实现质量 |

### 当前边界（非目标）

HomeFerry 专注做好「小米账号 → 本地控制台 → 原生 HomeKit IP 桥接」，以下能力当前**不在目标范围内**：
- Matter 协议或跨平台生态整合（如涂鸦、HomeKit 反向接入等）
- 摄像头实时音视频流（RTSP / HomeKit Secure Video）
- 通用第三方插件市场

## 快速开始

### 方式一：下载预编译可执行文件（Windows / Linux）

前往 [GitHub Releases](https://github.com/dameng324/HomeFerry/releases) 下载对应平台压缩包（解压即用，无需安装 Rust 或 Node.js）：
- **Windows x64**：`homeferry-vX.Y.Z-windows-x86_64.zip`
- **Linux x86_64**：`homeferry-vX.Y.Z-linux-x86_64.tar.gz`
- **Linux ARM64**：`homeferry-vX.Y.Z-linux-aarch64.tar.gz`

在终端中设置好局域网监听地址后直接启动（Windows PowerShell 示例）：

```powershell
$env:HOMEFERRY_HAP_ADDRESS = "192.168.1.50"   # 替换为本机局域网 IPv4
.\homeferry.exe
```

随后打开 `http://127.0.0.1:8080/`，跟随总览页中的 **首次桥接** 向导依次完成：**连接设置** 扫码登录米家 → **设备** 勾选要桥接的配件 → 扫描 Apple Home 配对二维码。

<a id="linux-with-docker-compose"></a>
### 方式二：Linux / NAS 使用 Docker Compose

支持 `linux/amd64` 与 `linux/arm64`（树莓派、ARM NAS 等），**GHCR 与国内 CNB 均已公开，免 `docker login` 直接拉取**。

<a id="headless-nas-such-as-flynas"></a>
#### 无头 NAS（飞牛 fnOS / 群晖 / Unraid / 通用 Linux）

1. 下载 [compose.yml](compose.yml) 到 NAS。使用 `ip -4 addr` 查询 NAS 局域网 IPv4 地址，修改环境变量中的 `HOMEFERRY_HAP_ADDRESS` 与 `HOMEFERRY_BIND_IP` 为该地址，并设置 `HOMEFERRY_ADMIN_USER` 与 `HOMEFERRY_ADMIN_PASSWORD`（保留 `/state` 命名卷）。
2. **国内网络或 NAS 推荐**：将 `compose.yml` 中的 `image` 替换为 CNB 国内源（无需登录，国内 CDN 直连）：

   ```yaml
   image: docker.cnb.cool/dameng324/homeferry:latest
   # 或使用 GitHub Container Registry：
   # image: ghcr.io/dameng324/homeferry:latest
   ```

3. 启动容器：

   ```sh
   docker compose up -d --pull always --wait
   ```

4. 在同一受信任局域网的电脑上打开 `http://NAS_IP:8080/` 并使用管理员账号登录。按照 **总览** 中的 **首次桥接** 向导完成扫码与配对。若页面无法访问或手机无法发现桥接器，请核对 `HOMEFERRY_BIND_IP`、`HOMEFERRY_HAP_ADDRESS`、`network_mode: host` 以及防火墙（UDP `5353` 与 TCP `51826`）。[NAS 详细排查与各平台说明](spec/current/deployment.md#nas-dashboard-access)

对于带本地浏览器的 Linux 桌面环境，可保留默认的 `127.0.0.1:8080` 绑定（无需开启登录）。更多环境变量与兼容性矩阵请见：[部署设置](spec/current/deployment.md#environment-settings) · [兼容性矩阵](spec/current/compatibility.md)

### 方式三：从源码编译（Windows / 开发者）

<a id="windows"></a>
### Windows

安装 stable Rust（MSVC 工具链）、Visual Studio C++ Build Tools 以及 Node.js 22.12 或更高版本：

```powershell
npm ci --prefix web
npm run build --prefix web
cargo run --locked --release
```

Release 编译产物已内嵌前端资源，可单文件独立运行。[HomeKit 配置](spec/current/homekit-bridge.md)

## 设备支持

| 设备类型 | HomeKit 能力示例 |
| --- | --- |
| Aqara 墙壁开关与 Yeelight 灯具 | 开关，以及按型号声明支持的亮度与色温调节 |
| Aqara 窗帘与小米空调 | 窗帘开度控制与原生恒温器（Thermostat）控制 |
| Aqara 门窗、秒秒测温湿度与小米人在传感器 | 门窗接触、温度、湿度、占用状态与光照度 |
| P8 直流变频风扇与 M2 空气净化器 | 档位风速与摇头、净化模式、空气质量与滤芯寿命 |
| M1 Super 晾衣架与云米 V1 浴霸 | 独立的晾衣架升降与照明配件，以及浴霸灯光控制 |

Web 控制台同时支持部分型号专属的家电控制（如扫地机回充、电视/音箱音量与洗衣机参数）。各型号修订版与具体暴露的控制能力请查看映射契约。[HomeKit 设备支持](spec/current/xiaomi-homekit.md) · [控制台控制说明](spec/current/dashboard.md)

## 安全与隐私设计

- **零明文账密输入**：采用小米官方二维码扫码授权，HomeFerry 不接触、不保存你的小米账号密码或短信验证码。
- **最小权限网络暴露**：管理端默认仅监听 `127.0.0.1`；只要绑定到局域网 IP，服务会强制要求设置管理员账号与密码。
- **日志脱敏保护**：日志与界面“复制脱敏诊断”严禁输出 cookie、token、配对码、设备 ID 或设备名称，仅保留脱敏请求编号与错误阶段。
- **公开规格查询**：MIoT 能力解析仅按公开 URN 请求 `miot-spec.org` 公开规格定义，不附带账号凭据或设备 ID。
- **MIT 许可边界清晰**：全部源码基于 MIT 协议发布，不引入受限集成代码。

## 开发与构建

每个克隆仓库首次开发前请先执行 `lefthook install` 以启用提交前格式检查。

```sh
npm test --prefix web
npm run build --prefix web
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

真机与 Apple Home 控制端验收流程请参见规范与测试清单；推送 `vX.Y.Z` Git 标签将自动构建多架构容器（同步推送至 GHCR 与 CNB）并发布 GitHub Releases 二进制包。[规范目录](spec/README.md) · [验收清单](docs/mvp-testing.md) · [发布流程说明](spec/current/deployment.md#container-releases)

HomeFerry 基于 [MIT 许可证](LICENSE)开源。
