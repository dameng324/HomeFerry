import assert from 'node:assert/strict';
import test from 'node:test';
import { confirmPower } from '../src/power-confirmation.ts';

const wait = async () => {};

test('keeps an acknowledged state pending through a stale read', async () => {
  const events = [];
  const observations = [{ on: false }, { on: true }];
  const result = await confirmPower({
    requested: true,
    write: async () => { events.push('write'); },
    read: async () => {
      const observed = observations.shift();
      events.push(observed.on);
      return observed;
    },
    isBusy: () => false,
    acknowledged: () => events.push('acknowledged'),
    wait,
  });
  assert.deepEqual(events, ['write', 'acknowledged', false, true]);
  assert.deepEqual(result, { confirmed: true, observed: { on: true } });
});

test('uses the latest readable value when confirmation expires', async () => {
  let reads = 0;
  const result = await confirmPower({
    requested: true,
    write: async () => {},
    read: async () => ({ on: reads++ === 0 ? false : null }),
    isBusy: () => false,
    acknowledged: () => {},
    wait,
  });
  assert.equal(reads, 4);
  assert.deepEqual(result, { confirmed: false, observed: { on: false } });
});

test('retries a busy write and stops on other write failures', async () => {
  const busy = new Error('busy');
  const rejected = new Error('provider rejected');
  let writes = 0;
  await assert.rejects(confirmPower({
    requested: true,
    write: async () => { throw ++writes === 1 ? busy : rejected; },
    read: async () => assert.fail('read before acknowledgement'),
    isBusy: error => error === busy,
    acknowledged: () => assert.fail('acknowledgement before a successful write'),
    wait,
  }), rejected);
  assert.equal(writes, 2);
});
