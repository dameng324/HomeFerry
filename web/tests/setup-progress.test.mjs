import assert from 'node:assert/strict';
import test from 'node:test';
import { setupProgress } from '../src/setup-progress.ts';

const lamp = { id: 'lamp', name: 'Test lamp', online: true };
const offline = { id: 'offline', name: 'Offline lamp', online: false };
const inventory = { snapshot: { devices: [offline, lamp] }, refreshing: false };
const selection = { enabled: true, selected: [], selectable: ['offline', 'lamp'], capabilities: { lamp: ['light'] } };
const bridge = { mode: 'live', advertise: true, paired: false, published_devices: [], revision: 2, last_read_revision: null };

function progress(account, devices = inventory, choices = selection, hap = bridge) {
  return setupProgress(account, devices, choices, { hap });
}

test('first setup resumes from account, inventory and persisted selection states', () => {
  assert.equal(progress('disconnected').stage, 'account');
  assert.equal(progress('authorized', { snapshot: null, refreshing: true }).stage, 'inventory');
  assert.equal(progress('authorized', { snapshot: { devices: [] } }).stage, 'empty');
  assert.equal(progress('authorized', inventory, { ...selection, selectable: [] }).stage, 'unavailable');
  assert.equal(progress('authorized', inventory, selection, null).stage, 'configure');
  assert.deepEqual(progress('authorized'), { stage: 'select', device: lamp });
  assert.equal(progress('authorized', inventory, { ...selection, selected: ['lamp'] }).stage, 'publication');
});

test('bridge publication, pairing and controller read remain separate', () => {
  const selected = { ...selection, selected: ['lamp'] };
  const published = { ...bridge, published_devices: ['lamp'] };
  assert.equal(progress('authorized', inventory, selected, published).stage, 'pair');
  assert.equal(progress('authorized', inventory, selected, { ...published, paired: true }).stage, 'controller');
  assert.equal(progress('authorized', inventory, selected, { ...published, paired: true, last_read_revision: 2 }).stage, 'check');
});
