import { expireLogin, rememberedLogin } from './admin-session';

export type AccountStatus = 'disconnected' | 'authorizing' | 'authorized';
export type Region = 'cn' | 'de' | 'sg' | 'us' | 'ru' | 'i2';
export type InventoryStatus = 'disconnected' | 'empty' | 'ready' | 'stale';

export interface Bridge {
  mode: 'live' | 'synthetic';
  address: string;
  advertise: boolean;
  paired: boolean;
  accessories: number;
  published_devices: string[];
  revision: number;
  last_read_revision: number | null;
}

export interface Management {
  version: string;
  requires_login: boolean;
  hap: Bridge | null;
}

export interface Home {
  id: string;
  name: string;
  shared: boolean;
  rooms: { id: string; name: string | null }[];
}

export interface Device {
  id: string;
  name: string;
  model: string | null;
  spec_type: string | null;
  online: boolean | null;
  directly_shared: boolean;
  locations: { home_id: string; room_id: string | null }[];
}

export interface Inventory {
  status: InventoryStatus;
  refreshing: boolean;
  last_error: string | null;
  snapshot: { region: string; fetched_at: number; homes: Home[]; devices: Device[] } | null;
}

export type RelayType = 'switch' | 'lightbulb' | 'outlet' | 'fan';
export type RelayMapping = { siid: number; kind: RelayType; hidden: boolean };
export type BridgePreview = { state: 'verified'; capabilities: string[]; accessories: number; channels?: RelayMapping[] }
  | { state: 'unverified' | 'specification_unavailable' | 'unsupported' | 'missing_relay_parent' | 'profile_mismatch' };

export interface Selection {
  enabled: boolean;
  selected: string[];
  selectable: string[];
  capabilities: Record<string, string[]>;
  previews?: Record<string, BridgePreview>;
  limit: number;
  accessory_count?: number;
}

export type ControlKind = 'switches' | 'lights' | 'air-conditioners' | 'airers' | 'bath-heaters';

export type RoomState =
  | { kind: 'contact'; open: boolean | null }
  | { kind: 'climate'; temperature: number | null; humidity: number | null }
  | { kind: 'presence'; occupied: boolean | null; illuminance: number | null }
  | { kind: 'fan'; on: boolean | null; level: number | null; swing: boolean | null }
  | { kind: 'purifier'; on: boolean | null; mode: 'auto' | 'sleep' | 'favorite' | null;
      particulates: number | null; filter_life: number | null; temperature: number | null; humidity: number | null };

export type ApplianceField = {
  label: string;
  writable: boolean;
  card: boolean;
  unit: string | null;
} & (
  | { kind: 'boolean'; value: boolean | null }
  | { kind: 'number'; value: number | null; range: [number, number, number] | null }
  | { kind: 'enum'; value: number | null; choices: { value: number; label: string }[] }
);

export interface ApplianceState {
  fields: Record<string, ApplianceField>;
  commands: Record<string, string>;
}

export type ApplianceOperation = { operation: 'set'; field: string; value: number | boolean }
  | { operation: 'command'; command: string };

export interface DevicePower {
  id: string;
  primary: number | null;
  channels: number;
  on: boolean | null;
  brightness?: number;
  color_temperature?: number;
  room_state?: RoomState;
  appliance?: ApplianceState;
}

export interface LightLevel {
  value: number | null;
  min: number;
  max: number;
  step: number;
  writable: boolean;
}

export interface ModeState {
  writable: boolean;
  choices: { value: number; name: string }[];
  value: number | null;
}

export interface SwingState {
  writable: boolean;
  value: boolean | null;
}

export interface ClimateState {
  temperature?: number | null;
  humidity?: number | null;
  target: LightLevel | null;
  fan: ModeState | null;
  vertical_swing: SwingState | null;
  horizontal_swing: SwingState | null;
}

export interface DeviceChannel {
  siid: number;
  label: string | null;
  on: boolean | null;
  mode: ModeState | null;
  brightness?: LightLevel;
  color_temperature?: LightLevel;
  climate?: ClimateState;
  lift?: boolean;
}

export type ControlValue = { field: 'power'; value: boolean }
  | { field: 'lift'; value: 'up' | 'down' | 'pause' }
  | { field: 'vertical_swing' | 'horizontal_swing'; value: boolean }
  | { field: 'mode' | 'brightness' | 'color_temperature' | 'target_temperature' | 'fan'; value: number };

export class HttpError extends Error {
  constructor(readonly status: number, readonly requestId: string | null,
    readonly operation: string | null = null, readonly failureTime: string | null = null,
    readonly accessoryLimit: { current: number; projected: number; maximum: number } | null = null) { super(`HTTP ${status}`); }
}

async function request(path: string, init?: RequestInit) {
  const token = rememberedLogin()?.token;
  const headers = new Headers(init?.headers);
  if (token) headers.set('Authorization', `Bearer ${token}`);
  const response = await fetch(path, { credentials: 'same-origin', cache: 'no-store', ...init, headers });
  if (response.status === 401 && response.headers.get('WWW-Authenticate')?.startsWith('Bearer ')) {
    expireLogin(token);
  }
  if (!response.ok) {
    const body = response.status === 409 && response.headers.get('Content-Type')?.includes('application/json')
      ? await response.json().catch(() => null) : null;
    const limit = body?.error === 'bridge_accessory_limit_exceeded'
      && [body.current, body.projected, body.maximum].every(Number.isSafeInteger) ? body : null;
    throw new HttpError(response.status, response.headers.get('X-HomeFerry-Request-Id'),
      response.headers.get('X-HomeFerry-Operation'), response.headers.get('X-HomeFerry-Failure-Time'), limit);
  }
  return response;
}

function postJson(path: string, body: unknown, signal?: AbortSignal) {
  return request(path, {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body), signal,
  });
}

export const api = {
  management: (): Promise<Management> => request('/api/management/status').then(r => r.json()),
  login: (user: string, password: string): Promise<{ token: string }> =>
    postJson('/api/management/login', { user, password }).then(r => r.json()),
  logout: () => request('/api/management/logout', { method: 'POST' }),
  xiaomiQr: (challenge: number, signal: AbortSignal) =>
    request(`/api/miot/auth/qr/image?v=${challenge}`, { signal }).then(r => r.blob()),
  refreshHomeKit: () => request('/api/management/hap/refresh', { method: 'POST' }),
  resetHomeKitPairings: () => request('/api/management/hap/reset-pairings', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ confirm: true }),
  }),
  homeKitSetupQr: (signal: AbortSignal) => request('/api/management/hap/setup-qr', { method: 'POST', signal }).then(r => r.blob()),
  account: (): Promise<{ status: AccountStatus; reauthorization_required?: boolean }> => request('/api/miot/auth/status').then(r => r.json()),
  inventory: (): Promise<Inventory> => request('/api/miot/inventory').then(r => r.json()),
  selection: (): Promise<Selection> => request('/api/miot/inventory/selection').then(r => r.json()),
  devicePower: (ids: string[], signal?: AbortSignal, includeRoomState = false): Promise<DevicePower[]> =>
    postJson('/api/miot/controls/power', { ids, include_room_state: includeRoomState }, signal).then(r => r.json()),
  deviceState: (kind: ControlKind, id: string, signal?: AbortSignal): Promise<{ channels: DeviceChannel[] }> =>
    postJson(`/api/miot/${kind}/state`, { id }, signal).then(r => r.json()),
  writeAppliance: (id: string, operation: ApplianceOperation) =>
    postJson('/api/miot/appliances/write', { id, ...operation }),
  writeDevice: (kind: ControlKind, id: string, siid: number, command: ControlValue) =>
    postJson(`/api/miot/${kind}/write`, { id, siid, ...command }),
  refreshInventory: () => request('/api/miot/inventory/refresh', { method: 'POST' }),
  beginQr: (region: Region) => request('/api/miot/auth/qr/start', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ region }),
  }),
  pollQr: (signal: AbortSignal): Promise<{ status: AccountStatus }> => request('/api/miot/auth/qr/poll', { method: 'POST', signal }).then(r => r.json()),
  refreshAccount: () => request('/api/miot/auth/refresh', { method: 'POST' }),
  unlink: () => request('/api/miot/auth/unlink', { method: 'POST' }),
  select: (id: string, selected: boolean) => request('/api/miot/inventory/selection', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id, selected }),
  }),
  mapRelay: (id: string, channel: RelayMapping) => postJson('/api/miot/inventory/mapping', { id, ...channel }),
};

export function explainXiaomiQr(error: unknown): string {
  if (error instanceof HttpError) {
    if (error.status === 401) return '小米账号服务拒绝了本次扫码授权。请在手机端查看登录或安全提示，再重新获取二维码。';
    if (error.status === 403) return '扫码授权需要确认访问权限。请检查小米 App 是否要求完成账号安全验证。';
    if (error.status === 429) return '小米暂时限制了扫码请求，请稍后再生成二维码。';
    if (error.status === 410) return '此二维码已过期或当前浏览器无法使用，请重新获取二维码。';
    if (error.status === 422) return '扫码账号或地区与原连接不同。请重新授权原账号，或在连接设置里确认解除原连接后更换账号。';
  }
  return explain(error);
}

export function explain(error: unknown): string {
  if (error instanceof HttpError && error.accessoryLimit) {
    const { current, projected, maximum } = error.accessoryLimit;
    return `超出单桥配件限额（当前 ${current}、变更后 ${projected}、最多 ${maximum}，含桥接器）。`;
  }
  if (!(error instanceof HttpError)) return '无法连接 HomeFerry，请确认服务仍在运行。';
  switch (error.status) {
    case 400: return '请求无效，设备可能已从清单中移除。';
    case 401: return '授权不可用或已过期，请检查米家账号状态。';
    case 403: return '请求未获允许，请通过已配置的管理地址访问，并确认米家应用权限。';
    case 410: return '扫码会话已过期，请重新获取二维码。';
    case 409: return '当前有操作正在运行，或已达到设备选择上限，请稍后再试。';
    case 429: return '米家暂时限制了请求频率，请稍后重试。';
    case 502: return '未能取得完整的米家响应；如果有上次的清单，仍会保留。';
    default: return `请求未成功（${error.message}）。`;
  }
}
