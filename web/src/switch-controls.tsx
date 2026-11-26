import { useCallback, useEffect, useRef, useState } from 'react';
import { api, explain, HttpError, type Device, type SwitchChannel, type SwitchPower, type SwitchValue } from './api';

export function isSwitch(device: Device) {
  return device.spec_type?.startsWith('urn:miot-spec-v2:device:switch:') ?? false;
}

export function switchError(error: unknown) {
  if (error instanceof HttpError) {
    if (error.status === 404) return '设备已不在当前清单中。';
    if (error.status === 422) return '该设备不支持此开关操作。';
    if (error.status === 502 || error.status === 504) return '米家未确认操作，请刷新状态。';
  }
  return explain(error);
}

export function useSwitchPower(enabled: boolean, paused: boolean, layout: string) {
  const [values, setValues] = useState(() => new Map<string, SwitchPower>());
  const revision = useRef(0);

  const update = useCallback((row: SwitchPower) => {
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
      for (const card of document.querySelectorAll<HTMLElement>('[data-quick-switch]')) {
        const rect = card.getBoundingClientRect();
        if (rect.bottom > 0 && rect.top < window.innerHeight && card.dataset.quickSwitch) {
          ids.add(card.dataset.quickSwitch);
        }
      }
      const visible = [...ids].slice(0, 24);
      if (!visible.length) return;
      const key = JSON.stringify(visible);
      if (last === key && Date.now() - lastRead < 15_000) return;
      reading = true;
      const requestRevision = revision.current;
      try {
        const rows = await api.switchPower(visible, controller.signal);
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
  }, [enabled, paused, layout]);

  return { values, update };
}

export function PowerButton({ label, on, busy, disabled, change }: {
  label: string;
  on: boolean | null;
  busy: boolean;
  disabled: boolean;
  change: (value: boolean) => void;
}) {
  return <button type="button" className="power-control" aria-label={label} aria-pressed={on ?? undefined}
    disabled={disabled || busy || on === null} onClick={() => change(!on)}>
    <span className="power-track" data-on={on === true} aria-hidden="true"><span /></span>
    <span>{busy ? '处理中…' : on === null ? '状态未知' : on ? '开' : '关'}</span>
  </button>;
}

export function SwitchDialog({ device, close, onPower }: {
  device: Device;
  close: () => void;
  onPower: (row: SwitchPower) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [channels, setChannels] = useState<SwitchChannel[] | null>(null);
  const [reading, setReading] = useState(true);
  const [pending, setPending] = useState<number | null>(null);
  const [error, setError] = useState('');
  const [attempt, setAttempt] = useState(0);

  const publishPower = useCallback((values: SwitchChannel[]) => {
    onPower({ id: device.id, primary: values[0]?.siid ?? null, channels: values.length, on: values[0]?.on ?? null });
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
        const result = await api.switchState(device.id, controller.signal);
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
        setError(switchError(cause));
      }
      setReading(false);
    }
    void load();
    return () => {
      controller.abort();
      window.clearTimeout(timer);
    };
  }, [device.id, attempt, publishPower]);

  function refresh() {
    setReading(true);
    setError('');
    setAttempt(value => value + 1);
  }

  async function apply(channel: SwitchChannel, command: SwitchValue) {
    if (!channels || pending !== null || reading) return;
    setPending(channel.siid);
    setError('');
    try {
      await api.writeSwitch(device.id, channel.siid, command);
      const next = channels.map(value => {
        if (value.siid !== channel.siid) return value;
        if (command.field === 'power') return { ...value, on: command.value };
        return { ...value, mode: value.mode && { ...value.mode, value: command.value } };
      });
      setChannels(next);
      if (command.field === 'power') publishPower(next);
    } catch (cause) {
      const next = channels.map(value => {
        if (value.siid !== channel.siid) return value;
        if (command.field === 'power') return { ...value, on: null };
        return { ...value, mode: value.mode && { ...value.mode, value: null } };
      });
      setChannels(next);
      if (command.field === 'power') publishPower(next);
      setError(switchError(cause));
    } finally {
      setPending(null);
    }
  }

  return <dialog ref={dialog} className="device-dialog" aria-labelledby="switch-dialog-title" onCancel={event => {
    event.preventDefault();
    close();
  }} onClick={event => {
    if (event.target !== event.currentTarget) return;
    const rect = event.currentTarget.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX >= rect.right || event.clientY < rect.top || event.clientY >= rect.bottom) close();
  }}>
    <header className="device-dialog-heading">
      <div><h2 id="switch-dialog-title">{device.name}</h2>{device.model && <p>{device.model}</p>}</div>
      <button type="button" className="icon-button" aria-label="关闭设备控制" onClick={close}>×</button>
    </header>
    <div className="device-dialog-body">
      {error && <p role="alert" className="device-control-error">{error}</p>}
      {reading && !channels && <p role="status">正在读取设备状态…</p>}
      {channels?.length === 0 && <p>此设备没有可用的开关通道。</p>}
      {channels?.map((channel, index) => {
        const name = channel.label || `通道 ${index + 1}`;
        const disabled = reading || pending !== null;
        return <section className="device-channel" key={channel.siid}>
          <div className="device-channel-heading">
            <h3>{name}</h3>
            <PowerButton label={`${name}电源`} on={channel.on} busy={pending === channel.siid} disabled={disabled} change={value => void apply(channel, { field: 'power', value })} />
          </div>
          {channel.mode && <label className="device-channel-mode">
            <span>开关模式</span>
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
