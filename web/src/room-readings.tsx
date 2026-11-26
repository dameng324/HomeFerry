import { useEffect, useRef } from 'react';
import type { Device, RoomState } from './api';
import { roomReadings, type RoomKind } from './room-state';

export function RoomReadings({ kind, state }: { kind: RoomKind; state?: RoomState }) {
  return <dl className="room-readings" aria-label="设备状态">
    {roomReadings(kind, state).map(([label, value]) => <div key={label}>
      <dt>{label}</dt>
      <dd data-available={value !== null}>{value ?? '暂无读数'}</dd>
    </div>)}
  </dl>;
}

export function RoomDeviceDialog({ device, kind, state, close }: {
  device: Device;
  kind: RoomKind;
  state?: RoomState;
  close: () => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const node = dialog.current;
    node?.showModal();
    return () => node?.close();
  }, []);

  return <dialog ref={dialog} className="device-dialog" aria-labelledby="room-device-title" onCancel={event => {
    event.preventDefault();
    close();
  }} onClick={event => {
    if (event.target !== event.currentTarget) return;
    const rect = event.currentTarget.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX >= rect.right || event.clientY < rect.top || event.clientY >= rect.bottom) close();
  }}>
    <header className="device-dialog-heading">
      <div><h2 id="room-device-title">{device.name}</h2>{device.model && <p>{device.model}</p>}</div>
      <button type="button" className="icon-button" aria-label="关闭设备状态" onClick={close}>×</button>
    </header>
    <div className="device-dialog-body"><RoomReadings kind={kind} state={state} /></div>
  </dialog>;
}
