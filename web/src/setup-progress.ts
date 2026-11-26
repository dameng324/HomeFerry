import type { AccountStatus, Device, Inventory, Management, Selection } from './api';

export function setupProgress(account: AccountStatus | null, inventory: Inventory | null, selection: Selection | null, management: Management | null) {
  if (account === null || !management || !inventory || !selection) return { stage: 'loading' } as const;
  if (account !== 'authorized') return { stage: 'account' } as const;
  if (inventory.refreshing || !inventory.snapshot) return { stage: 'inventory' } as const;
  const devices = inventory.snapshot.devices;
  if (!devices.length) return { stage: 'empty' } as const;
  const bridge = management.hap;
  if (!bridge || bridge.mode !== 'live' || (!bridge.advertise && !bridge.paired)) return { stage: 'configure' } as const;
  const selected = devices.filter(device => selection.selected.includes(device.id));
  const published = selected.find(device => bridge.published_devices.includes(device.id));
  if (published) {
    if (!bridge.paired) return { stage: 'pair', device: published } as const;
    if (bridge.last_read_revision !== bridge.revision) return { stage: 'controller', device: published } as const;
    return { stage: 'check', device: published } as const;
  }
  if (selected.length) return { stage: 'publication', device: selected[0] } as const;
  const candidates = selection.enabled ? devices.filter(device => device.online !== false && selection.selectable.includes(device.id)) : [];
  const recommendation: Device | undefined = candidates.find(device => device.online === true && selection.capabilities[device.id]?.includes('light'))
    ?? candidates.find(device => device.online === true) ?? candidates[0];
  return recommendation ? { stage: 'select', device: recommendation } as const : { stage: 'unavailable' } as const;
}
