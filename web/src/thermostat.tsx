import { useState } from 'react';
import { type ClimateState, type ControlValue, type DeviceChannel, type LightLevel, type SwingState } from './api';

const modeNames: Record<string, { label: string; tone: string }> = {
  cool: { label: '制冷', tone: 'cool' },
  cooling: { label: '制冷', tone: 'cool' },
  heat: { label: '制热', tone: 'heat' },
  heating: { label: '制热', tone: 'heat' },
  dry: { label: '除湿', tone: 'dry' },
  dehumidify: { label: '除湿', tone: 'dry' },
  fan: { label: '送风', tone: 'fan' },
  'fan only': { label: '送风', tone: 'fan' },
  auto: { label: '自动', tone: 'auto' },
  automatic: { label: '自动', tone: 'auto' },
};

const temperature = (value: number | null | undefined, precision = 2) => value == null ? '—' : `${Number(value.toFixed(precision))} °C`;

function Setpoint({ level, disabled, apply }: { level: LightLevel; disabled: boolean; apply: (value: number) => void }) {
  const [draft, setDraft] = useState<number | null>(null);
  const value = draft ?? level.value;
  const lastStep = Math.floor((level.max - level.min) / level.step + 1e-6);
  const index = value === null ? 0 : Math.max(0, Math.min(lastStep, Math.round((value - level.min) / level.step)));
  const move = (step: number) => setDraft(Number((level.min + (index + step) * level.step).toFixed(8)));
  return <div className="thermostat-target">
    <span>设定温度</span>
    <div className="thermostat-stepper">
      {level.writable && <button type="button" aria-label="降低设定温度" disabled={disabled || value === null || index === 0} onClick={() => move(-1)}>−</button>}
      <output aria-label="设定温度">{temperature(value, 8)}</output>
      {level.writable && <button type="button" aria-label="提高设定温度" disabled={disabled || (value !== null && index >= lastStep)} onClick={() => value === null ? setDraft(level.min) : move(1)}>+</button>}
    </div>
    {level.writable && <button type="button" className="button secondary small" disabled={disabled || draft === null || draft === level.value}
      onClick={() => { if (draft !== null) { apply(draft); setDraft(null); } }}>应用温度</button>}
  </div>;
}

function Swing({ state, label, disabled, change }: { state: SwingState; label: string; disabled: boolean; change: (value: boolean) => void }) {
  return <label className="device-channel-mode">
    <span>{label}</span>
    {state.value === null ? <span>状态未知</span> : <input type="checkbox" role="switch" checked={state.value}
      disabled={disabled || !state.writable} onChange={event => change(event.target.checked)} />}
  </label>;
}

export function Thermostat({ channel, climate, disabled, apply }: {
  channel: DeviceChannel;
  climate: ClimateState;
  disabled: boolean;
  apply: (command: ControlValue) => void;
}) {
  const mode = channel.mode;
  const selected = mode?.choices.find(choice => choice.value === mode.value);
  const tone = channel.on && selected ? modeNames[selected.name.toLowerCase()]?.tone : undefined;
  return <section className="thermostat" aria-label={channel.label || '空调温控'}>
    <div className="thermostat-display" data-tone={tone}>
      {climate.target
        ? <Setpoint level={climate.target} disabled={disabled} apply={value => apply({ field: 'target_temperature', value })} />
        : <div className="thermostat-target">{channel.on === null ? '电源状态未知' : channel.on ? '已开启' : '已关闭'}</div>}
      <div className="thermostat-readings">
        {climate.temperature !== undefined && <span>室温 <strong>{temperature(climate.temperature)}</strong></span>}
        {climate.humidity !== undefined && <span>湿度 <strong>{climate.humidity === null ? '—' : `${climate.humidity}%`}</strong></span>}
      </div>
    </div>
    <div className="thermostat-modes" role="group" aria-label="运行模式">
      <button type="button" aria-pressed={channel.on === false} disabled={disabled || channel.on === false}
        onClick={() => apply({ field: 'power', value: false })}>关闭</button>
      {mode?.choices.map(choice => <button type="button" key={choice.value}
        aria-pressed={channel.on === true && mode.value === choice.value}
        disabled={disabled || !mode.writable || (channel.on === true && mode.value === choice.value)}
        onClick={() => apply({ field: 'mode', value: choice.value })}>{modeNames[choice.name.toLowerCase()]?.label ?? choice.name}</button>)}
      {!mode?.writable && <button type="button" aria-pressed={channel.on === true} disabled={disabled || channel.on === true}
        onClick={() => apply({ field: 'power', value: true })}>开启</button>}
    </div>
    {(climate.fan || climate.vertical_swing || climate.horizontal_swing) && <div className="thermostat-options">
      {climate.fan && <label className="device-channel-mode">
        <span>风速</span>
        <select value={climate.fan.value ?? ''} disabled={disabled || !climate.fan.writable}
          onChange={event => apply({ field: 'fan', value: Number(event.target.value) })}>
          <option value="" disabled>状态未知</option>
          {climate.fan.choices.map(choice => <option key={choice.value} value={choice.value}>{choice.name.toLowerCase() === 'auto' ? '自动' : choice.name.replace(/^level\s*(\d+)$/i, '$1 档')}</option>)}
        </select>
      </label>}
      {climate.vertical_swing && <Swing state={climate.vertical_swing} label="上下摆风" disabled={disabled} change={value => apply({ field: 'vertical_swing', value })} />}
      {climate.horizontal_swing && <Swing state={climate.horizontal_swing} label="左右摆风" disabled={disabled} change={value => apply({ field: 'horizontal_swing', value })} />}
    </div>}
  </section>;
}
