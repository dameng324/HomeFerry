# 突破设备数量上限、配件自定义映射与品类扩展

**Status** Draft

**Drafted** 2026-11-28

**Approval** Pending review.

## 问题与范围

在实际全屋智能家庭场景中，当前有三项主要限制影响了重度用户的留存：
1. [小米设备桥接契约](../../current/xiaomi-homekit.md)目前将单桥接器可勾选设备数量限制在 **24 个**，而包含多个墙面开关与传感器的真实家庭很容易达到 40–100+ 台设备（HAP 规范单桥最多支持 150 个配件）。
2. 用户无法按需调整设备在 Apple Home 中的呈现方式——例如在多键开关上只勾选部分通道，或把控制传统吸顶灯的智能墙壁开关在 Apple Home 中显示为“灯（`Lightbulb`）”或“风扇（`Fan`）”。
3. 部分高频米家设备（如 RGB 彩光灯的色相/饱和度、加湿器 [0000A00E](../../current/xiaomi/0000A00E-humidifier.md)、取暖器 [0000A01A](../../current/xiaomi/0000A01A-heater.md) 等）目前仅支持控制台或尚未纳入 HomeKit 桥接。

本特性覆盖安全提升桥接设备数量上限、单设备/单通道 HomeKit 映射自定义，以及高频 HomeKit 品类扩展。摄像头视频流（RTP）、门锁以及依赖推送事件的无线开关不在本次范围内。[小米设备桥接](../../current/xiaomi-homekit.md) · [HAP 桥接器](../../current/homekit-bridge.md)

## 需求

1. **安全突破 24 台设备上限**：
   - 在满足小米云端接口限流与 HAP 单桥配件上限的前提下评估并提高可选设备数量上限，对云端属性轮询做有界分批与并发控制。
   - 确保设备增多后，目录刷新、`/accessories` 响应生成与每 5 秒属性轮询不会阻塞 HAP 控制写入或触发供应商限流。
2. **单设备与单通道 HomeKit 映射自定义**：
   - 允许用户在控制台为兼容设备选择安全的 HomeKit 展示类型覆盖（例如继电器通道在 `Switch`、`Lightbulb`、`Outlet` 之间切换），并支持隐藏多键开关中不需要桥接的通道。
   - 保持持久化的 AID/IID 分配与墓碑（tombstone）规则；类型覆盖变更时按规则更新配置版本号并保证已配对控制器身份不损坏。
3. **扩展高频 HomeKit 设备品类**：
   - 为声明了对应 MIoT 属性的设备补充 HomeKit 映射与读写往返支持：RGB 彩光（`Hue`、`Saturation`）、加湿器（`HumidifierDehumidifier` `BD`）以及取暖器（`HeaterCooler` / `Thermostat`）。
   - 每项新增映射均需以公开 MIoT 实例 fixture 与独立 HAP 控制器互操作测试作为前置条件，再更新[兼容性矩阵](../../current/compatibility.md)。

## 待决事项

- 结合小米云端批量属性查询上限与轮询延迟，确定安全的单桥设备上限（如 64、100 或按非桥接配件总数不超过 149 动态限制）。
- 明确设备类型覆盖（如 `Switch` 改为 `Lightbulb`）时的身份策略：是在原 AID 下切换服务 IID 并递增配置版本号，还是分配新 AID 并将旧 AID 标记墓碑，以避免 Apple Home 缓存旧服务类型。
- 确认设备级映射覆盖配置存放在 `xiaomi-session.redb`（跟随选择列表）还是 `hap.redb`，以及备份/恢复时的兼容性。

## 验收标准

- 自动化测试覆盖选择并发布超过 24 台设备（至新上限）的批量轮询边界与 `/accessories` 正确性。
- 将开关通道覆盖为 `Lightbulb` 后，Apple Home 预览与 `/accessories` 数据库按预期更新，且重启后身份保持稳定。
- 新增的彩光、加湿器与取暖器映射通过 MIoT fixture 测试及独立 HAP 控制器读/写/事件通知测试。

## 验证记录

待审阅并实施。
