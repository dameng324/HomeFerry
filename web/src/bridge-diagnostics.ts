import type { AccountStatus, Bridge, HttpError, Inventory } from './api';

export function authorizationStatus(account: AccountStatus | null) {
  switch (account) {
    case null: return { value: '读取中', note: '正在查询授权状态。' };
    case 'disconnected': return { value: '未连接', note: '扫码连接米家。' };
    case 'authorizing': return { value: '等待授权', note: '请在手机上确认。' };
    case 'authorized': return { value: '已连接', note: '米家授权有效。' };
  }
}

export function inventoryStatus(inventory: Inventory | null) {
  if (!inventory) return { value: '读取中', note: '正在查询设备清单。' };
  if (inventory.refreshing) return { value: '正在刷新', note: '正在从米家读取设备。' };
  if (inventory.status === 'disconnected') return { value: '等待授权', note: '连接米家后可加载设备。' };
  const count = inventory.snapshot?.devices.length ?? 0;
  const freshness = inventory.snapshot ? `最近读取 ${new Date(inventory.snapshot.fetched_at * 1000).toLocaleString('zh-CN')}。` : '';
  if (inventory.last_error) {
    const action = inventory.last_error === 'reauthorization_required' ? '重新扫码授权。'
      : inventory.last_error === 'rate_limited' ? '稍后再刷新设备。' : '请重新刷新设备。';
    return { value: '刷新失败', note: `${freshness}${action}` };
  }
  if (inventory.status === 'stale') return { value: '清单可能过期', note: `${freshness}请刷新设备。` };
  if (!inventory.snapshot) return { value: '尚未加载', note: '刷新设备以获取清单。' };
  return { value: `${count} 台设备`, note: count ? freshness : `${freshness}请核对账号和地区。` };
}

export function bridgeStatus(bridge: Bridge | null | undefined) {
  if (bridge === undefined) return { value: '读取中', note: '正在查询桥接状态。' };
  if (!bridge) return { value: '未启用', note: '检查 HOMEFERRY_HAP_ADDRESS 和启动配置。' };
  if (!bridge.paired) return { value: '待配对', note: bridge.advertise ? '在 Apple 家庭中添加 HomeFerry。' : '启用 mDNS 广播以显示配对码。' };
  const count = `已发布 ${bridge.accessories} 个配件。`;
  if (bridge.last_read_revision === null) return { value: '已配对', note: `${count}本次启动后尚未观察到控制器读取。` };
  if (bridge.last_read_revision !== bridge.revision) return { value: '等待控制器读取', note: `${count}请打开 Apple 家庭检查配件。` };
  return { value: '已读取配件配置', note: count };
}

export function diagnosticSummary(error: Pick<HttpError, 'status' | 'requestId' | 'operation' | 'failureTime'>, version: string | undefined) {
  const id = error.requestId;
  if (!id || !/^[0-9a-f]+-[0-9a-f]+$/.test(id)) return '';
  const lines = [`HomeFerry`, `Request ID: ${id}`, `HTTP: ${error.status}`];
  if (error.operation && /^[a-z_]{1,48}$/.test(error.operation)) lines.push(`Operation: ${error.operation}`);
  if (error.failureTime && /^\d{1,12}$/.test(error.failureTime)) {
    lines.push(`Time: ${new Date(Number(error.failureTime) * 1000).toISOString()}`);
  }
  if (version && /^[a-zA-Z0-9.+-]{1,64}$/.test(version)) lines.push(`Version: ${version}`);
  return lines.join('\n');
}
