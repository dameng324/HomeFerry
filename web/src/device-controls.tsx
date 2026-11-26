import { useCallback, useEffect, useRef, useState } from 'react';
import { api, explain, HttpError, type ControlKind, type ControlValue, type Device, type DeviceChannel, type DevicePower, type LightLevel } from './api';
import { Thermostat } from './thermostat';
import { lightAppearance } from './light-appearance';
import { confirmPower } from './power-confirmation';

export const powerUnconfirmed = '米家已接收操作，暂未读到目标状态。';

export function controlKind(device: Device): ControlKind | null {
  if (device.spec_type?.startsWith('urn:miot-spec-v2:device:switch:')) return 'switches';
  if (device.spec_type?.startsWith('urn:miot-spec-v2:device:light:')) return 'lights';
  if (device.spec_type?.startsWith('urn:miot-spec-v2:device:air-conditioner:')) return 'air-conditioners';
  if (device.spec_type === 'urn:miot-spec-v2:device:airer:0000A00D:mrbond-m1super:1') return 'airers';
  if (device.spec_type === 'urn:miot-spec-v2:device:bath-heater:0000A028:viomi-v1:1') return 'bath-heaters';
  return null;
}

function hasLightPower(kind: ControlKind) {
  return kind === 'lights' || kind === 'airers' || kind === 'bath-heaters';
}

export function controlError(error: unknown) {
  if (error instanceof HttpError) {
    if (error.status === 404) return '设备已不在当前清单中。';
    if (error.status === 422) return '该设备不支持此操作或数值。';
    if (error.status === 502 || error.status === 504) return '米家未确认操作，请刷新状态。';
  }
  return explain(error);
}

export function useDevicePower(enabled: boolean, paused: boolean, layout: string, focusedRoom: string | null) {
  const [values, setValues] = useState(() => new Map<string, DevicePower>());
  const revision = useRef(0);

  const update = useCallback((row: DevicePower) => {
    revision.current += 1;
    setValues(current => new Map(current).set(row.id, row));
  }, []);

  useEffect(() => {
    if (!enabled) setValues(new Map());
  }, [enabled]);

  useEffect(() => {
    if (!enabled || paused) return;
    const controller = new AbortController();
    let timer = 0;
    let reading = false;
    let last = '';
    let lastRead = 0;

    async function poll() {
      if (reading || controller.signal.aborted || document.visibilityState !== 'visible') return;
      const ids = new Set<string>();
      if (focusedRoom) {
        ids.add(focusedRoom);
      } else {
        for (const card of document.querySelectorAll<HTMLElement>('[data-card-state]')) {
          const rect = card.getBoundingClientRect();
          if (rect.bottom > 0 && rect.top < window.innerHeight && card.dataset.cardState) {
            ids.add(card.dataset.cardState);
          }
        }
      }
      const visible = [...ids].slice(0, 24);
      if (!visible.length) return;
      const key = JSON.stringify(visible);
      if (last === key && Date.now() - lastRead < 15_000) return;
      reading = true;
      const requestRevision = revision.current;
      try {
        const rows = await api.devicePower(visible, controller.signal, true);
        if (controller.signal.aborted || revision.current !== requestRevision) return;
        last = key;
        lastRead = Date.now();
        setValues(current => {
          const next = new Map(current);
          for (const id of visible) next.delete(id);
          for (const row of rows) next.set(row.id, row);
          return next;
        });
      } catch (error) {
        if (controller.signal.aborted || revision.current !== requestRevision || (error instanceof HttpError && error.status === 409)) return;
        last = key;
        lastRead = Date.now();
        setValues(current => {
          const next = new Map(current);
          for (const id of visible) next.delete(id);
          return next;
        });
      } finally {
        reading = false;
      }
    }

    function schedule() {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => void poll(), 180);
    }
    schedule();
    const interval = window.setInterval(schedule, 2500);
    window.addEventListener('scroll', schedule, { passive: true });
    window.addEventListener('resize', schedule);
    return () => {
      controller.abort();
      window.clearTimeout(timer);
      window.clearInterval(interval);
      window.removeEventListener('scroll', schedule);
      window.removeEventListener('resize', schedule);
    };
  }, [enabled, paused, layout, focusedRoom]);

  return { values, update };
}

export function PowerButton({ kind, label, on, busy, disabled, change, brightness, kelvin }: {
  kind: ControlKind;
  label: string;
  on: boolean | null;
  busy: boolean;
  disabled: boolean;
  change: (value: boolean) => void;
  brightness?: number | null;
  kelvin?: number | null;
}) {
  const light = hasLightPower(kind);
  return <button type="button" className={light ? 'power-control light-toggle' : 'power-control'}
    role={light ? undefined : 'switch'} aria-label={on === null ? `${label}，状态未知` : label}
    aria-checked={light ? undefined : on ?? false} aria-pressed={light ? on ?? undefined : undefined} aria-busy={busy}
    disabled={disabled || busy || on === null} onClick={() => change(!on)}>
    {light
      ? <span className="light-toggle-icon" style={on === true ? lightAppearance(brightness, kelvin) : undefined}>
          <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.65" strokeLinecap="round" strokeLinejoin="round">
            <path d="M9 17h6m-5 4h4M8 12a5 5 0 1 1 8 0c-1 1-1 3-1 3H9s0-2-1-3Z" />
            {on === true && <path d="M3 10h2m14 0h2M5 4l1.5 1.5M19 4l-1.5 1.5M12 1v1.5" />}
            {on === false && <path d="m4 3 16 16" />}
          </svg>
        </span>
      : <span className="power-track" data-on={on === true} aria-hidden="true"><span /></span>}
    <span>{busy ? '处理中…' : on === null ? '状态未知' : on ? '开' : '关'}</span>
  </button>;
}

function LightAdjustment({ level, label, unit, disabled, apply }: {
  level: LightLevel;
  label: string;
  unit: string;
  disabled: boolean;
  apply: (value: number) => void;
}) {
  const [draft, setDraft] = useState<number | null>(null);
  const value = draft ?? level.value;
  const valid = value !== null && value >= level.min && value <= level.max && (value - level.min) % level.step === 0;
  return <div className="device-level">
    <label className="device-level-label">
      <span>{label}</span>
      <output>{value === null ? '状态未知' : `${value} ${unit}`}</output>
      {level.writable && <input type="range" aria-label={label} min={level.min} max={level.max} step={level.step}
        value={value ?? level.min} disabled={disabled} onChange={event => setDraft(Number(event.target.value))} />}
    </label>
    {level.writable && <button type="button" className="button secondary small" aria-label={`应用${label}`} disabled={disabled || !valid || value === level.value}
      onClick={() => { if (value !== null && valid) apply(value); }}>应用</button>}
  </div>;
}

function changeChannel(channel: DeviceChannel, command: ControlValue, acknowledged: boolean): DeviceChannel {
  if (command.field !== 'mode' && command.field !== 'brightness' && command.field !== 'color_temperature') return channel;
  const level = channel[command.field];
  if (!level) return channel;
  return { ...channel, [command.field]: { ...level, value: acknowledged ? command.value : null } };
}

export function DeviceDialog({ device, kind, close, onPower }: {
  device: Device;
  kind: ControlKind;
  close: () => void;
  onPower: (row: DevicePower) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [channels, setChannels] = useState<DeviceChannel[] | null>(null);
  const [reading, setReading] = useState(true);
  const [pending, setPending] = useState<number | null>(null);
  const [error, setError] = useState('');
  const [liftNotice, setLiftNotice] = useState('');
  const [attempt, setAttempt] = useState(0);

  const publishPower = useCallback((values: DeviceChannel[]) => {
    const first = values[0];
    onPower({
      id: device.id, primary: first?.siid ?? null, channels: values.length, on: first?.on ?? null,
      brightness: first?.brightness?.value ?? undefined,
      color_temperature: first?.color_temperature?.value ?? undefined,
    });
  }, [device.id, onPower]);

  useEffect(() => {
    const node = dialog.current;
    if (!node) return;
    node.showModal();
    return () => node.close();
  }, []);

  useEffect(() => {
    const controller = new AbortController();
    let timer = 0;
    let attempts = 0;
    async function load() {
      try {
        const result = await api.deviceState(kind, device.id, controller.signal);
        if (controller.signal.aborted) return;
        setChannels(result.channels);
        publishPower(result.channels);
      } catch (cause) {
        if (controller.signal.aborted) return;
        if (cause instanceof HttpError && cause.status === 409 && attempts++ < 5) {
          timer = window.setTimeout(load, 400);
          return;
        }
        setChannels(null);
        setError(controlError(cause));
      }
      setReading(false);
    }
    void load();
    return () => {
      controller.abort();
      window.clearTimeout(timer);
    };
  }, [kind, device.id, attempt, publishPower]);

  function refresh() {
    setReading(true);
    setError('');
    setAttempt(value => value + 1);
  }

  async function apply(channel: DeviceChannel, command: ControlValue) {
    if (!channels || pending !== null || reading) return;
    setPending(channel.siid);
    setError('');
    setLiftNotice('');
    if (command.field === 'power') {
      const update = (on: boolean | null) => channels.map(row => row.siid === channel.siid ? { ...row, on } : row);
      const applyChannels = (rows: DeviceChannel[]) => {
        setChannels(rows);
        publishPower(rows);
      };
      try {
        const result = await confirmPower({
          requested: command.value,
          write: () => api.writeDevice(kind, device.id, channel.siid, command),
          read: async signal => {
            const { channels: rows } = await api.deviceState(kind, device.id, signal);
            const observed = rows.find(row => row.siid === channel.siid);
            return observed ? { on: observed.on, rows } : undefined;
          },
          isBusy: error => error instanceof HttpError && error.status === 409,
          acknowledged: () => applyChannels(update(command.value)),
        });
        applyChannels(result.observed?.rows ?? update(null));
        if (!result.confirmed) setError(powerUnconfirmed);
      } catch (cause) {
        applyChannels(update(null));
        setError(controlError(cause));
      } finally {
        setPending(null);
      }
      return;
    }
    let acknowledged = false;
    try {
      await api.writeDevice(kind, device.id, channel.siid, command);
      acknowledged = true;
      if (command.field === 'lift') setLiftNotice('米家已接收升降指令。');
    } catch (cause) {
      setError(controlError(cause));
    } finally {
      if (kind === 'air-conditioners') {
        if (command.field === 'mode') {
          publishPower(channels.map(value => value.siid === channel.siid ? { ...value, on: null } : value));
        }
        setReading(true);
        setAttempt(value => value + 1);
      } else {
        const next = channels.map(value => value.siid === channel.siid ? changeChannel(value, command, acknowledged) : value);
        setChannels(next);
        if (command.field === 'brightness' || command.field === 'color_temperature') publishPower(next);
      }
      setPending(null);
    }
  }

  return <dialog ref={dialog} className="device-dialog" aria-labelledby="device-dialog-title" onCancel={event => {
    event.preventDefault();
    if (pending === null) close();
  }} onClick={event => {
    if (pending !== null || event.target !== event.currentTarget) return;
    const rect = event.currentTarget.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX >= rect.right || event.clientY < rect.top || event.clientY >= rect.bottom) close();
  }}>
    <header className="device-dialog-heading">
      <div><h2 id="device-dialog-title">{device.name}</h2>{device.model && <p>{device.model}</p>}</div>
      <button type="button" className="icon-button" aria-label="关闭设备控制" disabled={pending !== null} onClick={close}>×</button>
    </header>
    <div className="device-dialog-body">
      {error && <p role="alert" className="device-control-error">{error}</p>}
      {liftNotice && <p role="status">{liftNotice}</p>}
      {reading && !channels && <p role="status">正在读取设备状态…</p>}
      {channels?.length === 0 && <p>此设备没有可用的控制通道。</p>}
      {channels?.map((channel, index) => {
        const name = channel.label || (hasLightPower(kind) && channels.length === 1 ? '灯光' : `通道 ${index + 1}`);
        const disabled = reading || pending !== null;
        if (channel.climate) {
          return <Thermostat key={channel.siid} channel={channel} climate={channel.climate} disabled={disabled}
            apply={command => void apply(channel, command)} />;
        }
        return <section className="device-channel" key={channel.siid}>
          <div className="device-channel-heading">
            <h3>{name}</h3>
            <PowerButton kind={kind} label={`${name}电源`} on={channel.on} brightness={channel.brightness?.value} kelvin={channel.color_temperature?.value} busy={pending === channel.siid} disabled={disabled} change={value => void apply(channel, { field: 'power', value })} />
          </div>
          {channel.brightness && <LightAdjustment key={`brightness:${attempt}:${channel.brightness.value}`} level={channel.brightness} label="亮度" unit="%" disabled={disabled}
            apply={value => void apply(channel, { field: 'brightness', value })} />}
          {channel.color_temperature && <LightAdjustment key={`temperature:${attempt}:${channel.color_temperature.value}`} level={channel.color_temperature} label="色温" unit="K" disabled={disabled}
            apply={value => void apply(channel, { field: 'color_temperature', value })} />}
          {channel.lift && <div className="thermostat-modes" role="group" aria-label="升降">
            {([['up', '上升'], ['down', '下降'], ['pause', '暂停']] as const).map(([value, label]) =>
              <button key={value} type="button" disabled={disabled} onClick={() => void apply(channel, { field: 'lift', value })}>{label}</button>)}
          </div>}
          {channel.mode && <label className="device-channel-mode">
            <span>{kind === 'lights' ? '灯光模式' : '开关模式'}</span>
            <select value={channel.mode.value ?? ''} disabled={disabled || !channel.mode.writable} onChange={event => void apply(channel, { field: 'mode', value: Number(event.target.value) })}>
              <option value="" disabled>状态未知</option>
              {channel.mode.choices.map(mode => <option key={mode.value} value={mode.value}>{mode.name}</option>)}
            </select>
          </label>}
        </section>;
      })}
    </div>
    <footer className="device-dialog-footer"><button className="button secondary" type="button" disabled={reading || pending !== null} onClick={refresh}>{reading ? '读取中…' : '刷新状态'}</button></footer>
  </dialog>;
}
