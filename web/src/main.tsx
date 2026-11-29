import { StrictMode, useCallback, useEffect, useMemo, useState, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { api, explain, explainXiaomiQr, HttpError, type AccountStatus, type Device, type Inventory, type Management, type Selection, type Region, type RelayType } from './api';
import { groupDevices } from './device-groups';
import { controlKind, DeviceDialog, PowerButton, controlError, powerUnconfirmed, useDevicePower } from './device-controls';
import { confirmPower } from './power-confirmation';
import { roomKind } from './room-state';
import { ApplianceCardReadings, RoomDeviceDialog, RoomReadings } from './room-readings';
import { applianceKind } from './appliance-state';
import { LoginGate } from './login-gate';
import { setupProgress } from './setup-progress';
import { authorizationStatus, bridgeStatus, diagnosticSummary, inventoryStatus } from './bridge-diagnostics';
import './style.css';

const paths = {
  ferry: 'M3 16l2 4h14l2-4H3zM7 16V9h10v7M10 9V5h4v4M4 13h16',
  grid: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
  device: 'M4 6h16v12H4zM8 21h8m-4-3v3M8 10h8m-8 4h3',
  user: 'M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2M16 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0z',
  home: 'm3 10 9-7 9 7v10H3zM9 20v-6h6v6',
  arrow: 'M5 12h14m-6-6 6 6-6 6',
  refresh: 'M20 11a8 8 0 0 0-14-5L3 9m0-5v5h5m-4 4a8 8 0 0 0 14 5l3-3m0 5v-5h-5',
  search: 'M16 10a6 6 0 1 1-12 0 6 6 0 0 1 12 0zm-2 5 6 6',
  plus: 'M12 5v14M5 12h14',
  minus: 'M5 12h14',
  link: 'M10 13a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1m2 6a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1',
  close: 'm6 6 12 12M6 18 18 6',
};

type IconName = keyof typeof paths;
type Page = 'overview' | 'devices' | 'connection';
type Tone = 'positive' | 'neutral' | 'warning';
const pages: { id: Page; text: string; icon: IconName }[] = [
  { id: 'overview', text: '总览', icon: 'grid' }, { id: 'devices', text: '设备', icon: 'device' }, { id: 'connection', text: '连接设置', icon: 'link' },
];

function Icon({ name, size = 20 }: { name: IconName; size?: number }) {
  return <svg aria-hidden="true" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.65" strokeLinecap="round" strokeLinejoin="round"><path d={paths[name]} /></svg>;
}

function Badge({ children, tone = 'neutral' }: { children: ReactNode; tone?: Tone }) {
  return <span className={`badge ${tone}`}><span aria-hidden="true" />{children}</span>;
}

const bridgeLabels: Record<string, string> = {
  switch: '开关', outlet: '插座', light: '灯光', brightness: '亮度', color_temperature: '色温',
  curtain: '窗帘开度', airer_lift: '晾衣架升降', thermostat: '温控', fan: '风扇', air_purifier: '净化器',
  rgb: '彩光', humidifier: '加湿器',
  contact: '门窗开合', occupancy: '有人／无人', illuminance: '照度', temperature: '温度', humidity: '湿度',
  air_quality: '空气质量', filter_life: '滤芯寿命',
};

function getPage(): Page { return pages.find(page => `#${page.id}` === window.location.hash)?.id ?? 'overview'; }

function HomeKitPairing({ refreshStatus, initiallyOpen = false }: { refreshStatus: () => Promise<void>; initiallyOpen?: boolean }) {
  const [open, setOpen] = useState(initiallyOpen);
  const [source, setSource] = useState('');
  const [failure, setFailure] = useState<{ message: string; id: string | null } | null>(null);

  useEffect(() => {
    if (!open) return;
    const controller = new AbortController();
    let objectUrl = '';
    void api.homeKitSetupQr(controller.signal).then(image => {
      if (controller.signal.aborted) return;
      objectUrl = URL.createObjectURL(image);
      setSource(objectUrl);
    }).catch(cause => {
      if (controller.signal.aborted) return;
      const error = cause instanceof HttpError ? cause : null;
      setFailure({ message: error?.status === 404 ? '当前无法扫码，请检查桥接状态。' : explain(cause), id: error?.requestId ?? null });
    });
    return () => {
      controller.abort();
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  }, [open]);

  useEffect(() => {
    if (!source) return;
    const timer = window.setInterval(() => { void refreshStatus().catch(() => undefined); }, 2500);
    return () => window.clearInterval(timer);
  }, [source, refreshStatus]);

  return <div className="pairing-panel">
    <button className="button primary" aria-expanded={open} aria-controls="homekit-setup" onClick={() => {
      setSource('');
      setFailure(null);
      setOpen(!open);
    }}>{open ? '隐藏配对二维码' : '显示配对二维码'}</button>
    <div id="homekit-setup" hidden={!open}>
      {failure ? <p role="alert">{failure.message}{failure.id && <> 诊断编号 <code>{failure.id}</code></>}</p>
        : source ? <div className="qr-card">
          <img src={source} alt="Apple 家庭配对二维码" width={232} height={232} />
          <p>在同一局域网的 iPhone 上打开「家庭」，选择「添加配件」，然后扫描二维码。</p>
        </div> : <p role="status">正在加载二维码…</p>}
    </div>
  </div>;
}

function XiaomiQr({ challenge }: { challenge: number }) {
  const [image, setImage] = useState('');
  const [error, setError] = useState('');
  useEffect(() => {
    const controller = new AbortController();
    let url = '';
    void api.xiaomiQr(challenge, controller.signal).then(blob => {
      if (controller.signal.aborted) return;
      url = URL.createObjectURL(blob);
      setImage(url);
    }).catch(cause => {
      if (!controller.signal.aborted) setError(explain(cause));
    });
    return () => {
      controller.abort();
      if (url) URL.revokeObjectURL(url);
    };
  }, [challenge]);

  return <div className="qr-card">
    {error ? <p role="alert">{error}</p> : image ? <>
      <img width="240" height="240" alt="小米账号扫码登录二维码" src={image} />
      <p role="status">请在手机上扫码并确认。小米返回授权结果后，此页面会自动更新。</p>
    </> : <p role="status">正在加载二维码…</p>}
  </div>;
}

function App({ signOut }: { signOut?: () => void }) {
  const [page, setPage] = useState<Page>(getPage);
  const [management, setManagement] = useState<Management | null>(null);
  const [account, setAccount] = useState<AccountStatus | null>(null);
  const [reauthorization, setReauthorization] = useState(false);
  const [inventory, setInventory] = useState<Inventory | null>(null);
  const [selection, setSelection] = useState<Selection | null>(null);
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState('');
  const [failureRequest, setFailureRequest] = useState<HttpError | null>(null);
  const [notice, setNotice] = useState('');
  const [search, setSearch] = useState('');
  const [homeFilter, setHomeFilter] = useState('');
  const [selectedOnly, setSelectedOnly] = useState(false);
  const [region, setRegion] = useState<Region>('cn');
  const [challenge, setChallenge] = useState(0);
  const [pollStopped, setPollStopped] = useState(false);
  const [openDeviceId, setOpenDeviceId] = useState<string | null>(null);
  const [pendingPower, setPendingPower] = useState<string | null>(null);
  const [pendingAppliance, setPendingAppliance] = useState(false);

  const refreshManagement = useCallback(async () => {
    setManagement(await api.management());
  }, []);

  const reload = useCallback(async () => {
    const status = await api.management();
    setManagement(status);
    const [session, devices, selected] = await Promise.all([
      api.account(), api.inventory(), api.selection(),
    ]);
    setAccount(session?.status ?? null);
    setReauthorization(Boolean(session?.reauthorization_required));
    setInventory(devices);
    setSelection(selected);
  }, []);

  useEffect(() => {
    const update = () => setPage(getPage());
    window.addEventListener('hashchange', update);
    return () => window.removeEventListener('hashchange', update);
  }, []);

  useEffect(() => { void reload().catch(e => setError(explain(e))); }, [reload]);
  useEffect(() => {
    if (pending) return;
    const timer = window.setInterval(() => {
      if (document.visibilityState === 'visible') void reload().catch(e => setError(explain(e)));
    }, 15_000);
    return () => window.clearInterval(timer);
  }, [pending, reload]);

  useEffect(() => {
    if (account !== 'authorizing' || pollStopped || pending) return;
    const controller = new AbortController();
    let timer = 0;
    async function check() {
      try {
        const result = await api.pollQr(controller.signal);
        if (controller.signal.aborted) return;
        if (result.status === 'authorized') {
          setAccount('authorized');
          setPending('inventory');
          setNotice('米家已连接，正在加载设备。');
          try {
            await api.refreshInventory();
            setNotice('米家设备已加载。');
          } catch (cause) {
            setNotice('');
            if (!(cause instanceof HttpError && cause.status === 409)) {
              setError(explain(cause));
              setFailureRequest(cause instanceof HttpError ? cause : null);
            }
          } finally {
            await reload().catch(() => undefined);
            setPending(null);
          }
        } else { timer = window.setTimeout(check, 1400); }
      } catch (cause) {
        if (controller.signal.aborted) return;
        if (cause instanceof HttpError && cause.status === 409) { timer = window.setTimeout(check, 1500); return; }
        setPollStopped(true);
        setError(explainXiaomiQr(cause));
        setFailureRequest(cause instanceof HttpError ? cause : null);
        await reload().catch(() => undefined);
      }
    }
    timer = window.setTimeout(check, 1400);
    return () => { controller.abort(); window.clearTimeout(timer); };
  }, [account, challenge, pending, pollStopped, reload]);

  async function act(key: string, work: () => Promise<unknown>, success: string, describeError = explain) {
    if (pending) return;
    setPending(key); setError(''); setFailureRequest(null); setNotice('');
    try { await work(); await reload(); setNotice(success); }
    catch (cause) { setError(describeError(cause)); setFailureRequest(cause instanceof HttpError ? cause : null); await reload().catch(() => undefined); }
    finally { setPending(null); }
  }

  const snapshot = inventory?.snapshot;
  const selectedIds = useMemo(() => new Set(selection?.selected), [selection]);
  const selectableIds = useMemo(() => new Set(selection?.selectable), [selection]);
  const publishedIds = useMemo(() => new Set(management?.hap?.published_devices), [management]);
  const canRefresh = account === 'authorized';
  const openDevice = page === 'devices' && canRefresh && openDeviceId !== null
    ? snapshot?.devices.find(device => device.id === openDeviceId && device.online !== false)
    : undefined;
  const openKind = openDevice && controlKind(openDevice);
  const openRoomKind = openDevice ? roomKind(openDevice.spec_type) : null;
  const openApplianceKind = openDevice && applianceKind(openDevice.spec_type);
  const cardLayout = JSON.stringify([snapshot?.fetched_at, homeFilter, search, selectedOnly, selectedOnly ? selection?.selected : null]);
  const { values: devicePower, update: updatePower } = useDevicePower(
    page === 'devices' && canRefresh, Boolean(openKind || pendingPower || pending || pendingAppliance), cardLayout,
    openRoomKind || openApplianceKind ? openDevice?.id ?? null : null,
  );
  useEffect(() => {
    if (!openDevice) setOpenDeviceId(null);
  }, [openDevice]);
  const onRefresh = () => void act('inventory', api.refreshInventory, '设备清单已更新。');
  const grouped = useMemo(() => groupDevices(snapshot?.homes ?? [], snapshot?.devices ?? [], homeFilter, search, selectedOnly, selectedIds), [snapshot, homeFilter, search, selectedOnly, selectedIds]);

  async function setQuickPower(device: Device, value: boolean) {
    const current = devicePower.get(device.id);
    const kind = controlKind(device);
    if (device.online === false || pendingPower || pending || !kind || !current || current.primary === null) return;
    const channel = current.primary;
    setPendingPower(device.id);
    setError('');
    setFailureRequest(null);
    setNotice('');
    try {
      const result = await confirmPower({
        requested: value,
        write: () => api.writeDevice(kind, device.id, channel, { field: 'power', value }),
        read: async signal => (await api.devicePower([device.id], signal))
          .find(row => row.id === device.id && row.primary === channel),
        isBusy: error => error instanceof HttpError && error.status === 409,
        acknowledged: () => updatePower({ ...current, on: value }),
      });
      updatePower(result.observed ?? { ...current, on: null });
      if (!result.confirmed) setError(powerUnconfirmed);
    } catch (cause) {
      updatePower({ ...current, on: null });
      setError(controlError(cause));
      setFailureRequest(cause instanceof HttpError ? cause : null);
    } finally {
      setPendingPower(null);
    }
  }

  function renderDevice(device: Device) {
    const offline = device.online === false;
    const selected = selectedIds.has(device.id);
    const selectable = selectableIds.has(device.id);
    const published = publishedIds.has(device.id);
    const control = canRefresh && !offline && controlKind(device);
    const readings = canRefresh && !offline && roomKind(device.spec_type);
    const appliance = canRefresh && !offline && applianceKind(device.spec_type);
    const state = devicePower.get(device.id);
    const power = control ? state : undefined;
    const powerLabel = power && power.channels > 1 ? `${device.name}的第一个通道电源` : `${device.name}电源`;
    const hasDetails = control || readings || appliance;
    const preview = selection?.previews?.[device.id];
    const features = (preview?.state === 'verified' ? preview.capabilities : selection?.capabilities?.[device.id])?.map(key => bridgeLabels[key] ?? key);
    const eligibility = preview?.state === 'verified' || selectable ? '可桥接'
      : preview?.state === 'specification_unavailable' ? '暂时无法获取设备规格'
      : preview?.state === 'missing_relay_parent' ? '未找到对应的主开关'
      : preview?.state === 'unverified' ? '等待型号验证'
      : preview && (controlKind(device) || applianceKind(device.spec_type)) ? '仅网页可控'
      : preview ? '当前型号不支持桥接' : '桥接资格待确认';
    const bridgeTitle = selected ? '移出桥接' : '加入桥接';
    return <li key={device.id} className="device-card" data-offline={offline || undefined} data-card-state={hasDetails ? device.id : undefined}>
      {hasDetails && <button type="button" className="device-card-trigger"
        aria-label={`${control ? '控制' : appliance ? '查看设备' : '查看状态'} ${device.name}`}
        aria-haspopup="dialog" disabled={Boolean(pendingPower || pending)} onClick={() => setOpenDeviceId(device.id)} />}
      <div className="device-card-heading">
        <h4 className="device-card-title">{device.name}</h4>
        {(selected || selectable || published) && <div className="bridge-indicator">
          {(selected || selectable) && <button type="button" className="bridge-toggle" aria-label={`${device.name}的桥接选择`}
            title={bridgeTitle} aria-pressed={selected}
            aria-busy={pending === device.id} disabled={Boolean(pending || pendingPower) || !canRefresh || !selection?.enabled}
            onClick={() => void act(device.id, () => api.select(device.id, !selected), selected ? '已保存移出操作。' : '已保存桥接选择。')}>
            <Icon name={selected ? 'minus' : 'plus'} size={18} />
          </button>}
          {published && <span className="bridge-publication" role="img" aria-label="桥接已发布" title="桥接已发布" />}
        </div>}
      </div>
      {offline && <span className="device-offline">离线</span>}
      {device.online === null && <span className="device-offline">连接状态未知</span>}
      <div className="device-bridge-preview">
        <span>{eligibility}{selected && ' · 已选择'}{published && ' · 已发布'}</span>
        {preview?.state === 'verified' || features?.length ? <details><summary>Apple 家庭配件预览</summary>
          {preview?.state === 'verified' && <p>{preview.accessories} 个配件</p>}
          {Boolean(features?.length) && <p>{features?.join('、')}</p>}
          {preview?.state === 'verified' && preview.channels?.map((channel, index) =>
            <div className="bridge-channel" key={channel.siid}>
              <label>通道 {index + 1} 类型
                <select value={channel.kind} disabled={Boolean(pending || pendingPower)} onChange={event => {
                  const kind = event.currentTarget.value as RelayType;
                  if (kind === channel.kind) return;
                  if (window.confirm('更换类型会替换这个回路在 Apple 家庭中的配件。房间、场景和自动化可能需要重新设置。')) {
                    void act(device.id, () => api.mapRelay(device.id, { ...channel, kind }), '已保存配件类型。');
                  }
                }}>
                  <option value="switch">开关</option>
                  <option value="lightbulb">灯</option>
                  <option value="outlet">插座</option>
                  <option value="fan">风扇</option>
                </select>
              </label>
              <label><input type="checkbox" checked={!channel.hidden} disabled={Boolean(pending || pendingPower)}
                onChange={event => {
                  const hidden = !event.currentTarget.checked;
                  void act(device.id, () => api.mapRelay(device.id, { ...channel, hidden }), '已保存通道设置。');
                }} />桥接此通道</label>
            </div>)}
        </details> : preview?.state === 'profile_mismatch' && <p>设备规格缺少桥接所需的控制或读数。</p>}
      </div>
      {control && <div className="device-card-power">
        <PowerButton kind={control} label={powerLabel} on={power?.on ?? null} brightness={power?.brightness} kelvin={power?.color_temperature}
          busy={pendingPower === device.id} disabled={Boolean(pendingPower || pending)} change={value => void setQuickPower(device, value)} />
        {power && power.channels > 1 && <small>通道 1</small>}
      </div>}
      {readings && <RoomReadings kind={readings} state={state?.room_state} />}
      {appliance && !readings && <ApplianceCardReadings state={state?.appliance} />}
    </li>;
  }
  const accountTone = account === 'authorized' ? 'positive' : 'neutral';
  const accountSummary = authorizationStatus(account);
  const inventorySummary = inventoryStatus(inventory);
  const homeKitSummary = bridgeStatus(management?.hap);
  const accountLabel = accountSummary.value;
  const qrVisible = account === 'authorizing' && !pollStopped;
  const progress = setupProgress(account, inventory, selection, management);
  const beginQr = () => void act('qr', async () => {
    await api.beginQr(region);
    setChallenge(value => value + 1);
    setPollStopped(false);
  }, '已获取二维码，请在手机上确认。', explainXiaomiQr);
  const qrControls = <>
    <label className="region-picker">米家地区 <select value={region} disabled={Boolean(pending) || qrVisible} onChange={event => setRegion(event.target.value as Region)}><option value="cn">中国大陆</option><option value="sg">新加坡</option><option value="de">欧洲</option><option value="us">美国</option><option value="ru">俄罗斯</option><option value="i2">印度</option></select></label>
    {qrVisible && <XiaomiQr key={challenge} challenge={challenge} />}
    <button className="button primary" disabled={!management || Boolean(pending)} onClick={beginQr}>{pending === 'qr' ? '正在获取…' : qrVisible ? '更新二维码' : '扫码连接米家'}</button>
  </>;

  function renderSetup() {
    switch (progress.stage) {
      case 'loading': return <p role="status">正在读取桥接状态…</p>;
      case 'account': return <><p>选择米家 App 使用的地区，然后扫码授权。</p>{qrControls}</>;
      case 'inventory':
      case 'empty':
        if (pending === 'inventory' || inventory?.refreshing) return <p role="status">正在加载米家设备…</p>;
        return <><p>{progress.stage === 'empty' ? '此地区的清单中没有设备，请核对米家账号和地区。' : '设备清单尚未加载，请重试。'}</p><button className="button primary" disabled={Boolean(pending)} onClick={onRefresh}>刷新设备</button></>;
      case 'configure': return <p>请确认部署配置中的 <code>HOMEFERRY_HAP_ADDRESS</code> 指向宿主机的局域网地址，并启用真实设备桥接和 mDNS 广播，然后重启 HomeFerry。</p>;
      case 'unavailable': return <><p>{selection?.enabled ? '当前清单没有在线或连接状态未知且通过桥接验证的设备。' : '当前清单缺少可验证的账号归属。'}</p><a className="button secondary" href="#devices">查看设备清单</a></>;
      case 'select': return <>
        <p>建议先桥接「{progress.device.name}」。</p>
        <div className="setup-actions">
          <button className="button primary" disabled={Boolean(pending)} onClick={() => void act(progress.device.id, () => api.select(progress.device.id, true), '已保存桥接选择。')}>桥接这台设备</button>
          <a href="#devices" className="button secondary">选择其他设备</a>
        </div>
      </>;
      case 'publication': return <><p role="status">「{progress.device.name}」已选中，正在等待桥接发布。</p><a href="#devices" className="button secondary">查看已选设备</a></>;
      case 'pair': return <>
        <p>「{progress.device.name}」已发布。用另一块屏幕打开面板，即可用配对的 iPhone 扫码。</p>
        <HomeKitPairing initiallyOpen refreshStatus={refreshManagement} />
      </>;
      case 'controller': return <p role="status">「{progress.device.name}」已发布。打开 iPhone 上的「家庭」，在现有 HomeFerry 桥接中查看该设备。正在等待控制器读取当前配件配置。</p>;
      case 'check': return <p>控制器已读取当前配件配置。在 Apple 家庭中试用「{progress.device.name}」的一项控制或查看它的读数。</p>;
    }
  }

  return <div className="app-shell">
    {openDevice && openKind && <DeviceDialog key={openDevice.id} device={openDevice} kind={openKind} close={() => setOpenDeviceId(null)} onPower={updatePower} />}
    {openDevice && (openRoomKind || openApplianceKind) && <RoomDeviceDialog key={openDevice.id} device={openDevice} kind={openRoomKind} applianceKind={openApplianceKind}
      state={devicePower.get(openDevice.id)} pending={pendingAppliance} onPending={setPendingAppliance} onRead={updatePower} close={() => setOpenDeviceId(null)} />}
    <aside className="sidebar">
      <a className="brand" href="#overview"><span className="brand-symbol"><Icon name="ferry" size={24} /></span><span>HomeFerry<small>本地家庭桥接</small></span></a>
      <div className="sidebar-caption">工作区</div>
      <nav aria-label="控制台导航">{pages.map(item => <a key={item.id} href={`#${item.id}`} className={page === item.id ? 'nav-link active' : 'nav-link'} aria-current={page === item.id ? 'page' : undefined}><Icon name={item.icon} />{item.text}</a>)}</nav>
      <div className="sidebar-footer"><span className="online-dot" />{management ? `HomeFerry v${management.version}` : 'HomeFerry'}</div>
    </aside>
    <main className="workspace">
      <header className="topbar"><span>HomeFerry <span aria-hidden="true"> / </span> {pages.find(item => item.id === page)?.text}</span><div className="topbar-actions"><Badge tone={management ? 'positive' : 'neutral'}>{management ? '服务在线' : '连接中'}</Badge>{signOut && <button type="button" className="button secondary small" onClick={signOut}>退出登录</button>}</div></header>
      <div className="content mx-auto w-full">
        {error && <div className="banner warning" role="alert"><strong>操作失败</strong><span>{error}</span>{failureRequest?.requestId && <>
          <code>诊断编号：{failureRequest.requestId}</code>
          <DiagnosticCopy key={failureRequest.requestId} text={diagnosticSummary(failureRequest, management?.version)} />
        </>}<button className="icon-button" aria-label="关闭错误提示" onClick={() => setError('')}><Icon name="close" size={18} /></button></div>}
        {notice && <div className="banner" role="status"><span>{notice}</span><button className="icon-button" aria-label="关闭通知" onClick={() => setNotice('')}><Icon name="close" size={18} /></button></div>}
        {page === 'overview' && <>
          <section className="hero"><div><div className="eyebrow">HOMEFERRY CONTROL DECK</div><h1>智能家居桥接</h1><p>连接米家与 Apple 家庭，在本机管理设备和桥接范围。</p><a href={account === 'authorized' ? '#devices' : '#connection'} className="button primary">{account === 'authorized' ? '查看设备' : '查看连接设置'}<Icon name="arrow" size={17} /></a></div><div className="hero-motif" aria-hidden="true"><Icon name="ferry" size={102} /></div></section>
          <div className="summary-grid grid gap-4 md:grid-cols-3">
            <Summary icon="user" title="米家账号" {...accountSummary} href="#connection" action="查看授权" />
            <Summary icon="device" title="设备清单" {...inventorySummary} href="#devices" action="查看设备" />
            <Summary icon="home" title="HomeKit 桥接" {...homeKitSummary} href="#connection" action="查看桥接" />
          </div>
          <section className="panel setup-guide" aria-label="首次桥接"><h2>首次桥接</h2>{renderSetup()}</section>
        </>}
        {page === 'devices' && <>
          <div className="page-heading"><div><div className="eyebrow">INVENTORY</div><h1>设备</h1><p>{snapshot ? `${snapshot.homes.length} 个家庭 · ${snapshot.devices.length} 台设备 · ${selection?.selected.length ?? 0} 台已选择` : '从米家读取家庭、房间和设备。'}</p></div><button className="button primary" onClick={onRefresh} disabled={!canRefresh || Boolean(pending)}><Icon name="refresh" size={17} />{pending === 'inventory' || inventory?.refreshing ? '正在刷新…' : '刷新设备'}</button></div>
          {inventory?.status === 'stale' && <div className="banner warning" role="status"><strong>清单可能过期</strong><span>正在显示上次成功读取的数据。{inventory.last_error ? `错误：${inventory.last_error}` : ''}</span></div>}
          {!snapshot ? <Empty icon="device" title="还没有设备清单" text={canRefresh ? '点击「刷新设备」读取米家家庭和设备。' : '先在连接设置中授权米家账号，再刷新设备。'} action={!canRefresh && <a href="#connection" className="button secondary">前往连接设置</a>} /> : <section className="panel device-panel">
            <div className="toolbar"><label className="search"><Icon name="search" size={17} /><input aria-label="搜索设备" placeholder="搜索名称、型号或设备 ID" value={search} onChange={e => setSearch(e.target.value)} /></label><label><span className="sr-only">按家庭筛选</span><select value={homeFilter} onChange={e => setHomeFilter(e.target.value)}><option value="">全部家庭</option>{snapshot.homes.map(home => <option key={home.id} value={home.id}>{home.name}</option>)}</select></label><label className="check"><input type="checkbox" checked={selectedOnly} onChange={e => setSelectedOnly(e.target.checked)} />仅显示已选择</label></div>
            {!selection?.enabled && <p className="device-hint">当前清单缺少可识别的账号归属，不能保存桥接选择。</p>}
            {selection?.enabled && selection.accessory_count !== undefined && <p className="device-hint">单桥配件 {selection.accessory_count}／{selection.limit}（含桥接器）</p>}
            {grouped.count ? <div className="device-groups">
              {grouped.homes.map(home => <section key={home.id} className="device-home">
                <h2>{home.label}{home.shared && <span className="device-home-shared">共享家庭</span>}</h2>
                {home.rooms.map(room => <section key={room.id === null ? 'unassigned' : `room:${room.id}`} className="device-room">
                  <h3>{room.label}<span className="room-count">{room.devices.length} 台</span></h3>
                  <ul className="device-card-grid">{room.devices.map(renderDevice)}</ul>
                </section>)}
              </section>)}
              {grouped.shared.length > 0 && <section className="device-room"><h2>直接共享<span className="room-count">{grouped.shared.length} 台</span></h2><ul className="device-card-grid">{grouped.shared.map(renderDevice)}</ul></section>}
              {grouped.unassigned.length > 0 && <section className="device-room"><h2>未分配家庭<span className="room-count">{grouped.unassigned.length} 台</span></h2><ul className="device-card-grid">{grouped.unassigned.map(renderDevice)}</ul></section>}
            </div> : <div className="empty-inline">没有匹配的设备。</div>}
            <footer className="panel-footer">{grouped.count} 台设备 · {snapshot.region} · 更新于 {new Date(snapshot.fetched_at * 1000).toLocaleString('zh-CN')}<span>在设备卡上查看 Apple 家庭配件预览。</span></footer>
          </section>}
        </>}
        {page === 'connection' && <>
          <div className="page-heading"><div><div className="eyebrow">CONNECTIONS</div><h1>连接设置</h1><p>检查授权、桥接状态和本机监听地址。</p></div></div>
          <div className="connections grid gap-5 lg:grid-cols-2">
            <section className="panel"><div className="card-header"><span className="tile"><Icon name="user" /></span><div><h2>米家账号</h2><p>通过小米账号二维码连接</p></div><Badge tone={accountTone}>{accountLabel}</Badge></div>
              <div className="card-body">
                <p>选择与米家 App 一致的地区。在手机上扫描小米提供的二维码并确认；HomeFerry 不接收小米密码或验证码。</p>
                {reauthorization && <p>原账号需要重新授权。继续使用原地区和账号可保留已有桥接配件。</p>}
                {account !== 'authorized' && qrControls}
              </div>
              <div className="card-actions">
              <button className="button secondary" disabled={Boolean(pending) || account !== 'authorized'} onClick={() => void act('account', api.refreshAccount, '米家授权已刷新。')}>刷新授权</button>
              <button className="button danger" disabled={Boolean(pending) || (!reauthorization && (!account || account === 'disconnected'))} onClick={() => { if (window.confirm('解除原米家连接及当前清单？原账号发布的配件将从桥接移除。')) void act('unlink', api.unlink, '已解除本地账号连接。'); }}>解除连接</button></div>
            </section>
            <section className="panel"><div className="card-header"><span className="tile"><Icon name="home" /></span><div><h2>Apple 家庭桥接</h2><p>原生 HomeKit IP 服务</p></div><Badge tone={management?.hap?.paired ? 'positive' : 'neutral'}>{management?.hap ? management.hap.paired ? '已配对' : '未配对' : '未启动'}</Badge></div>
              <div className="card-body">{management?.hap ? <dl><dt>运行模式</dt><dd>{management.hap.mode === 'live' ? '米家设备桥接' : '合成设备测试'}</dd><dt>监听地址</dt><dd><code>{management.hap.address}</code></dd><dt>mDNS 广播</dt><dd>{management.hap.advertise ? '已启用' : '已关闭'}</dd><dt>发布设备 / 配置版本</dt><dd>{management.hap.accessories} / {management.hap.revision}</dd><dt>控制器最近读取版本</dt><dd>{management.hap.last_read_revision ?? '本次启动后未读取'}</dd></dl> : <p>当前没有启动 HAP。设置服务端的 <code>HOMEFERRY_HAP_ADDRESS</code> 来启用桥接。</p>}</div>
              <div className="card-actions">
                <button className="button secondary" onClick={() => void act('status', async () => undefined, '连接状态已更新。')} disabled={Boolean(pending)}><Icon name="refresh" size={17} />更新状态</button>
                {management?.hap?.advertise && <button className="button primary" onClick={() => void act('homekit-refresh', api.refreshHomeKit, '已重新广播 Apple 家庭配件配置。')} disabled={Boolean(pending)}>刷新 Apple 家庭</button>}
                {management?.hap?.paired && <button className="button danger" disabled={Boolean(pending)} onClick={() => {
                  if (window.confirm('清除这台桥接的所有 Apple 家庭配对并重新显示二维码？以前配对的家庭需要重新添加。')) {
                    void act('homekit-reset', api.resetHomeKitPairings, 'Apple 家庭配对已清除，可以重新扫码。');
                  }
                }}>清除配对</button>}
              </div>
              {management?.hap?.advertise && !management.hap.paired && <HomeKitPairing refreshStatus={refreshManagement} />}
              {management?.hap && !management.hap.advertise && !management.hap.paired && <p>启用 mDNS 广播后即可扫码配对。</p>}
            </section>
          </div>
        </>}
        <footer className="bottom">HomeFerry <span>·</span> 本地控制台</footer>
      </div>
    </main>
  </div>;
}

function DiagnosticCopy({ text }: { text: string }) {
  const [selectable, setSelectable] = useState(false);
  const [copied, setCopied] = useState(false);
  if (!text) return null;
  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
    } catch { setSelectable(true); }
  }
  return <>
    <button type="button" className="button secondary small" onClick={() => void copy()}>{copied ? '诊断已复制' : '复制脱敏诊断'}</button>
    {selectable && <textarea className="diagnostic-excerpt" aria-label="脱敏诊断，选中后复制" rows={6} readOnly value={text} onFocus={event => event.currentTarget.select()} />}
  </>;
}

function Summary({ icon, title, value, note, href, action }: { icon: IconName; title: string; value: string; note: string; href: string; action: string }) {
  return <section className="panel summary"><span className="tile"><Icon name={icon} /></span><div><h2>{title}</h2><strong>{value}</strong><p>{note}</p><a className="summary-action" href={href}>{action}</a></div></section>;
}

function Empty({ icon, title, text, action }: { icon: IconName; title: string; text: string; action?: ReactNode }) {
  return <section className="panel empty"><span className="tile"><Icon name={icon} size={26} /></span><h2>{title}</h2><p>{text}</p>{action}</section>;
}

createRoot(document.getElementById('root')!).render(
  <StrictMode><LoginGate>{signOut => <App signOut={signOut} />}</LoginGate></StrictMode>
);
