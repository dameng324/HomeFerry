import { useEffect, useRef } from 'react';
import type { ApplianceState, Device, DevicePower, RoomState } from './api';
import { applianceReadings } from './appliance-state';
import { ApplianceControls } from './appliance-controls';
import { roomReadings, type RoomKind } from './room-state';

export function RoomReadings({ kind, state }: { kind: RoomKind; state?: RoomState }) {
  return <Readings values={roomReadings(kind, state)} />;
}

export function ApplianceCardReadings({ state }: { state?: ApplianceState }) {
  const values = applianceReadings(state, true);
  return values.length ? <Readings values={values} /> : <p className="room-readings">暂无读数</p>;
}

function Readings({ values }: { values: [string, string | null][] }) {
  return <dl className="room-readings" aria-label="设备状态">
    {values.map(([label, value]) => <div key={label}>
      <dt>{label}</dt>
      <dd data-available={value !== null}>{value ?? '暂无读数'}</dd>
    </div>)}
  </dl>;
}

export function RoomDeviceDialog({ device, kind, applianceKind, state, pending, onPending, onRead, close }: {
  device: Device;
  kind: RoomKind | null;
  applianceKind?: string;
  state?: DevicePower;
  pending: boolean;
  onPending: (value: boolean) => void;
  onRead: (row: DevicePower) => void;
  close: () => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const node = dialog.current;
    node?.showModal();
    return () => node?.close();
  }, []);

  const native = state?.appliance;
  const roomValues = kind ? roomReadings(kind, state?.room_state) : [];
  const values = [...(native && kind === 'fan' ? [] : native && kind === 'purifier' ? roomValues.slice(2) : roomValues), ...applianceReadings(native)];
  return <dialog ref={dialog} className="device-dialog" aria-labelledby="room-device-title" onCancel={event => {
    event.preventDefault();
    if (!pending) close();
  }} onClick={event => {
    if (pending || event.target !== event.currentTarget) return;
    const rect = event.currentTarget.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX >= rect.right || event.clientY < rect.top || event.clientY >= rect.bottom) close();
  }}>
    <header className="device-dialog-heading">
      <div><h2 id="room-device-title">{device.name}</h2>{device.model && <p>{device.model}</p>}</div>
      <button type="button" className="icon-button" aria-label="关闭设备详情" disabled={pending} onClick={close}>×</button>
    </header>
    <div className="device-dialog-body">
      {values.length > 0 && <Readings values={values} />}
      {native && applianceKind && <ApplianceControls deviceId={device.id} kind={applianceKind} state={native} pending={pending} onPending={onPending} onRead={onRead} />}
      {values.length === 0 && (!native || (!Object.keys(native.fields).length && !Object.keys(native.commands).length)) && <p>暂无读数</p>}
    </div>
  </dialog>;
}
