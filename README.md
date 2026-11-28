<h1 align="center">HomeFerry</h1>
<p align="center">用独立的 Rust 服务，将米家（Xiaomi Home）设备轻量桥接到 Apple Home。</p>

<p align="center">
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml"><img alt="Windows and Linux CI" src="https://github.com/dameng324/HomeFerry/actions/workflows/rust.yml/badge.svg"></a>
  <a href="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml"><img alt="GHCR release workflow" src="https://github.com/dameng324/HomeFerry/actions/workflows/ghcr.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-137a6e"></a>
</p>

<p align="center">
  简体中文 · <a href="README.en.md">English</a>
</p>

<p align="center">
  <a href="#快速开始">快速开始</a> · <a href="#设备支持">设备支持</a> · <a href="spec/current/homekit-bridge.md">HomeKit 配置</a> · <a href="spec/current/deployment.md">部署文档</a>
</p>

## HomeFerry 能做什么

- 通过米家 App 扫描二维码授权，将你的家庭、房间与设备列表加载到本地 Web 控制台。
- 在浏览器中直接控制已支持的设备，并自由勾选要桥接的配件；勾选开关会展示该型号可暴露给 Apple Home 的能力预览。
- 在局域网内配对原生 HomeKit IP 桥接器。HomeFerry 会将配件身份与配对信息持久化保存在私有状态目录中。

```mermaid
flowchart LR
    Xiaomi["米家 (Xiaomi Home)"] <-->|"区域签名请求"| Ferry["HomeFerry"]
    Ferry <-->|"原生 HomeKit IP"| Apple["Apple Home"]
    Browser["本地 Web 控制台"] <-->|"Loopback HTTP"| Ferry
```

## 快速开始

### Windows

安装 stable Rust（MSVC 工具链）与 Visual Studio C++ Build Tools，前端构建需要 Node.js 22.12 或更高版本。

```powershell
npm ci --prefix web
npm run build --prefix web
cargo run --locked --release
```

打开 `http://127.0.0.1:8080/`，进入 **连接设置** 扫码登录小米账号；切换到 **设备** 刷新设备列表并勾选需要桥接的配件；随后启用 HAP 监听并使用私有配对码将桥接器添加到 Apple 家庭。Release 编译产物已内嵌前端静态资源，可单文件独立运行。[HomeKit 配置](spec/current/homekit-bridge.md)

<a id="linux-with-docker-compose"></a>
### Linux（Docker Compose）

<a id="headless-nas-such-as-flynas"></a>
### 无头 NAS（如飞牛 NAS）

1. 将 [compose.yml](compose.yml) 保存到 NAS 上。使用 `ip -4 addr` 查询 NAS 的局域网 IPv4 地址，在 Compose 环境变量中同时将 `HOMEFERRY_HAP_ADDRESS` 与 `HOMEFERRY_BIND_IP` 设为该地址，并设置 `HOMEFERRY_ADMIN_USER` 和 `HOMEFERRY_ADMIN_PASSWORD`，保留其中的命名状态卷（volume）。
2. 在 NAS 上使用具备包读取权限的 GitHub 账号以及包含 `read:packages` 权限的经典个人访问令牌（PAT）登录 GHCR：

   ```sh
   docker login ghcr.io
   docker compose up -d --pull always --wait
   ```

3. 在同一受信任局域网的电脑上打开 `http://NAS_IP:8080/` 并使用管理员账号登录。可在侧边栏查看当前版本或执行 `docker compose logs homeferry`。按照总览页中的 **首次桥接** 向导完成配置。若页面无法访问，请核对分配的局域网 IP、`HOMEFERRY_BIND_IP`、控制台端口以及防火墙设置。[NAS 排查指南](spec/current/deployment.md#nas-dashboard-access)

对于带本地浏览器的 Linux 系统，可保留默认的 loopback 控制台绑定并访问 `http://127.0.0.1:8080/`。管理监听默认使用 HTTP。平台、网络与设备的已验证范围请参见兼容性矩阵。[部署设置](spec/current/deployment.md#environment-settings) · [兼容性矩阵](spec/current/compatibility.md)

## 设备支持

| 设备类型 | HomeKit 能力示例 |
| --- | --- |
| Aqara 墙壁开关与 Yeelight 灯具 | 开关，以及按型号声明支持的亮度与色温调节 |
| Aqara 窗帘与小米空调 | 窗帘开度控制与原生恒温器（Thermostat）控制 |
| Aqara 门窗、秒秒测温湿度与小米人在传感器 | 门窗接触、温度、湿度、占用状态与光照度 |
| P8 直流变频风扇与 M2 空气净化器 | 档位风速与摇头、净化模式、空气质量与滤芯寿命 |
| M1 Super 晾衣架与云米 V1 浴霸 | 独立的晾衣架升降与照明配件，以及浴霸灯光控制 |

Web 控制台同时支持部分型号专属的家电控制（如扫地机回充、电视/音箱音量与洗衣机参数）。各型号修订版与具体暴露的控制能力请查看映射契约。[HomeKit 设备支持](spec/current/xiaomi-homekit.md) · [控制台控制说明](spec/current/dashboard.md)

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

真机与 Apple Home 控制端验收流程请参见规范与测试清单；推送 Git 版本标签将自动触发 Linux 容器镜像发布。[规范目录](spec/README.md) · [验收清单](docs/mvp-testing.md) · [容器发布说明](spec/current/deployment.md#container-releases)

HomeFerry 基于 [MIT 许可证](LICENSE)开源。
