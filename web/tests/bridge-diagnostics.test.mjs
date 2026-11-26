import assert from 'node:assert/strict';
import test from 'node:test';
import { authorizationStatus, bridgeStatus, diagnosticSummary, inventoryStatus } from '../src/bridge-diagnostics.ts';

test('authorization, inventory failures and unread revisions have separate status', () => {
  assert.equal(authorizationStatus('authorizing').value, '等待授权');
  const snapshot = { fetched_at: 1720000000, devices: [{}] };
  assert.equal(inventoryStatus({ status: 'stale', snapshot }).value, '清单可能过期');
  assert.match(inventoryStatus({ snapshot, last_error: 'rate_limited' }).note, /稍后/);
  const basic = { paired: true, accessories: 1, last_read_revision: null, revision: 2 };
  assert.match(bridgeStatus(basic).note, /尚未观察到/);
  assert.equal(bridgeStatus({ ...basic, last_read_revision: 1 }).value, '等待控制器读取');
  assert.equal(bridgeStatus({ ...basic, last_read_revision: 2 }).value, '已读取配件配置');
});

test('diagnostic copy contains only correlated metadata', () => {
  const error = { status: 410, requestId: '1-34', operation: 'xiaomi_qr_poll', failureTime: '1720000000', message: 'secret', token: 'fixture-password' };
  const summary = diagnosticSummary(error, '0.1.5');
  assert.match(summary, /1-34\nHTTP: 410\nOperation: xiaomi_qr_poll/);
  assert.match(summary, /2024-07-03/);
  assert.doesNotMatch(summary, /secret|fixture-password/);
});
