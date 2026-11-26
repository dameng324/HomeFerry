import { useState } from 'react';
import { api, HttpError, type ApplianceField, type ApplianceOperation, type ApplianceState, type DevicePower } from './api';
import { choiceLabel, fieldReading } from './appliance-state';
import { controlError } from './device-controls';
import { confirmPower } from './power-confirmation';

type Apply = (operation: ApplianceOperation) => void;

function Setting({ id, field, disabled, slider, apply }: {
  id: string; field: ApplianceField; disabled: boolean; slider: boolean; apply: Apply;
}) {
  const [draft, setDraft] = useState<string>();
  const current = field.value === null ? '' : String(field.value);
  const displayed = draft ?? current;
  let input;
  let target: number | boolean | undefined;
  if (field.kind === 'boolean') {
    target = displayed === '' ? undefined : displayed === 'true';
    input = <select value={displayed} disabled={disabled} onChange={event => setDraft(event.target.value)}>
      <option value="" disabled>暂无读数</option><option value="true">开</option><option value="false">关</option>
    </select>;
  } else if (field.kind === 'enum') {
    const valid = field.choices.some(choice => String(choice.value) === displayed);
    target = valid ? Number(displayed) : undefined;
    input = <select value={valid ? displayed : ''} disabled={disabled} onChange={event => setDraft(event.target.value)}>
      <option value="" disabled>{fieldReading(field) ?? '暂无读数'}</option>
      {field.choices.map(choice => <option key={choice.value} value={choice.value}>{choiceLabel(choice.label)}</option>)}
    </select>;
  } else if (field.range) {
    const [min, max, step] = field.range;
    const value = Number(displayed);
    const steps = (value - min) / step;
    target = displayed !== '' && value >= min && value <= max && Math.abs(steps - Math.round(steps)) < 1e-6 ? value : undefined;
    input = <input type={slider ? 'range' : 'number'} min={min} max={max} step={step} value={displayed === '' && slider ? min : displayed}
      disabled={disabled} onChange={event => setDraft(event.target.value)} />;
  }
  const readback = fieldReading(field) ?? '暂无读数';
  return <div className="device-level">
    <label className="device-level-label appliance-setting">
      <span>{field.label}</span><output>{slider && draft !== undefined ? `${draft} %` : readback}</output>{input}
    </label>
    <button className="button secondary small" type="button" aria-label={`应用${field.label}`} disabled={disabled || target === undefined || target === field.value}
      onClick={() => { if (target !== undefined) apply({ operation: 'set', field: id, value: target }); }}>应用</button>
  </div>;
}

export function ApplianceControls({ deviceId, kind, state, pending, onPending, onRead }: {
  deviceId: string; kind: string; state: ApplianceState; pending: boolean;
  onPending: (pending: boolean) => void; onRead: (row: DevicePower) => void;
}) {
  const [notice, setNotice] = useState('');
  const [error, setError] = useState('');
  const [revision, setRevision] = useState(0);
  async function apply(operation: ApplianceOperation) {
    if (pending) return;
    onPending(true);
    setError('');
    setNotice('');
    try {
      const result = await confirmPower({
        requested: true,
        write: () => api.writeAppliance(deviceId, operation),
        read: async signal => {
          const row = (await api.devicePower([deviceId], signal, true)).find(row => row.id === deviceId);
          if (!row?.appliance) return undefined;
          const on = operation.operation === 'command' || row.appliance.fields[operation.field]?.value === operation.value;
          return { row, on };
        },
        isBusy: error => error instanceof HttpError && error.status === 409,
        acknowledged: () => setNotice('米家已接收指令。'),
      });
      if (result.observed) onRead(result.observed.row);
      if (!result.confirmed) setNotice('米家已接收指令，状态尚未确认。');
    } catch (cause) {
      setError(controlError(cause));
    } finally {
      setRevision(value => value + 1);
      onPending(false);
    }
  }
  const settings = Object.entries(state.fields).filter(([, field]) => field.writable);
  const commands = Object.entries(state.commands);
  const curtainTarget = kind === 'curtain' && state.fields.target?.writable;
  if (!settings.length && !commands.length) return null;
  return <section className="device-channel" aria-label="设备控制">
    {error && <p className="device-control-error" role="alert">{error}</p>}
    {notice && <p role="status">{notice}</p>}
    {(commands.length > 0 || curtainTarget) && <div className="thermostat-modes" role="group" aria-label="设备操作">
      {curtainTarget && <>
        <button type="button" disabled={pending} onClick={() => void apply({ operation: 'set', field: 'target', value: 100 })}>全开</button>
        <button type="button" disabled={pending} onClick={() => void apply({ operation: 'set', field: 'target', value: 0 })}>全关</button>
      </>}
      {commands.map(([command, label]) => <button key={command} type="button" disabled={pending} onClick={() => void apply({ operation: 'command', command })}>{label}</button>)}
    </div>}
    {settings.map(([id, field]) => <Setting key={`${id}:${revision}`} id={id} field={field} disabled={pending}
      slider={kind === 'curtain' && id === 'target'} apply={operation => void apply(operation)} />)}
  </section>;
}
