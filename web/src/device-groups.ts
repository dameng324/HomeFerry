import type { Device, Home } from './api';

interface RoomGroup {
  id: string | null;
  label: string;
  devices: Device[];
}

interface HomeGroup {
  id: string;
  label: string;
  shared: boolean;
  rooms: RoomGroup[];
}

interface InventoryView {
  homes: HomeGroup[];
  shared: Device[];
  unassigned: Device[];
  count: number;
}

const collator = new Intl.Collator('zh-CN', { numeric: true });

export function groupDevices(
  homes: Home[],
  devices: Device[],
  homeFilter: string,
  search: string,
  selectedOnly: boolean,
  selectedIds: ReadonlySet<string>,
): InventoryView {
  const homesById = new Map(homes.map(home => [home.id, home]));
  const groups = new Map<string, { home: HomeGroup; rooms: Map<string | null, RoomGroup> }>();
  const result: InventoryView = { homes: [], shared: [], unassigned: [], count: 0 };
  const query = search.trim().toLowerCase();

  for (const device of [...devices].sort((a, b) => collator.compare(a.name, b.name))) {
    if (selectedOnly && !selectedIds.has(device.id)) continue;
    if (query && ![device.name, device.model, device.id].some(text => text?.toLowerCase().includes(query))) continue;
    const placements = device.locations.filter(location => !homeFilter || location.home_id === homeFilter);
    if (homeFilter && placements.length === 0) continue;
    result.count++;
    if (placements.length === 0) {
      (device.directly_shared ? result.shared : result.unassigned).push(device);
      continue;
    }

    const visited = new Set<RoomGroup>();
    for (const { home_id, room_id } of placements) {
      const home = homesById.get(home_id);
      let group = groups.get(home_id);
      if (!group) {
        group = {
          home: { id: home_id, label: home?.name || home_id, shared: home?.shared ?? false, rooms: [] },
          rooms: new Map(),
        };
        groups.set(home_id, group);
      }
      let room = group.rooms.get(room_id);
      if (!room) {
        const metadata = home?.rooms.find(item => item.id === room_id);
        room = { id: room_id, label: metadata?.name || room_id || '未分配房间', devices: [] };
        group.rooms.set(room_id, room);
        group.home.rooms.push(room);
      }
      if (!visited.has(room)) {
        room.devices.push(device);
        visited.add(room);
      }
    }
  }

  result.homes = Array.from(groups.values(), group => group.home);
  result.homes.sort((a, b) => Number(a.shared) - Number(b.shared) || collator.compare(a.label, b.label));
  for (const home of result.homes) {
    home.rooms.sort((a, b) => Number(a.id === null) - Number(b.id === null) || collator.compare(a.label, b.label));
  }
  return result;
}
