import assert from 'node:assert/strict';
import { test } from 'node:test';
import { groupDevices } from '../src/device-groups.ts';

const homes = [
  { id: 'a', name: 'Home A', shared: false, rooms: [{ id: 'r', name: 'Bedroom' }, { id: 's', name: 'Study' }] },
  { id: 'b', name: 'Home B', shared: true, rooms: [{ id: 'r', name: 'Bedroom' }] },
];
const place = (home_id, room_id) => ({ home_id, room_id });
const device = (id, locations, directly_shared = false) => ({ id, locations, directly_shared, name: `Device ${id}`, model: `model-${id}` });
const devices = [
  device('1', [place('a', 'r'), place('a', 's'), place('b', 'r'), place('b', 'r')]),
  device('2', [place('a', null)]),
  device('3', [], true),
  device('4', []),
];
const selected = new Set(['1', '3']);

test('keeps distinct rooms by home and counts devices once across placements', () => {
  const result = groupDevices(homes, devices, '', '', false, selected);
  assert.equal(result.count, 4);
  assert.deepEqual(result.homes.map(home => [home.id, home.rooms.map(room => [room.id, room.devices.map(device => device.id)])]), [
    ['a', [['r', ['1']], ['s', ['1']], [null, ['2']]]],
    ['b', [['r', ['1']]]],
  ]);
  assert.deepEqual(result.shared.map(device => device.id), ['3']);
  assert.deepEqual(result.unassigned.map(device => device.id), ['4']);
});

test('applies home, selection and search filters to the grouped view', () => {
  const filtered = groupDevices(homes, devices, 'b', ' MODEL-1 ', true, selected);
  assert.equal(filtered.count, 1);
  assert.deepEqual(filtered.homes.map(home => home.id), ['b']);
  assert.deepEqual(filtered.shared, []);
  assert.equal(groupDevices(homes, devices, 'a', 'model-2', true, selected).count, 0);
  assert.equal(groupDevices(homes, devices, '', '', true, selected).count, 2);
});
