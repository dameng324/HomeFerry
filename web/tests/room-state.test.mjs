import assert from 'node:assert/strict';
import test from 'node:test';
import { roomKind, roomReadings } from '../src/room-state.ts';

test('renders zero, negative readings and unavailable fields distinctly', () => {
  assert.deepEqual(roomReadings('climate', { kind: 'climate', temperature: -7.3, humidity: null }), [
    ['温度', '-7.3 °C'], ['湿度', null],
  ]);
  assert.deepEqual(roomReadings('presence', { kind: 'presence', occupied: false, illuminance: 0 }), [
    ['人体存在', '无人'], ['照度', '0 lx'],
  ]);
  assert.deepEqual(roomReadings('contact', { kind: 'contact', open: false }), [['门窗', '已关闭']]);
  assert.deepEqual(roomReadings('contact'), [['门窗', null]]);
});

test('renders native fan and purifier states and excludes the protected outlet', () => {
  assert.deepEqual(roomReadings('fan', { kind: 'fan', on: false, level: 2, swing: true }), [
    ['电源', '关'], ['风速', '2 档'], ['水平摆头', '开'],
  ]);
  assert.deepEqual(roomReadings('purifier', {
    kind: 'purifier', on: true, mode: 'sleep', particulates: 5, filter_life: 0,
    temperature: 21.5, humidity: 37,
  }), [['电源', '开'], ['模式', '睡眠'], ['PM2.5', '5 µg/m³'], ['滤芯寿命', '0 %'], ['温度', '21.5 °C'], ['湿度', '37 %']]);
  assert.equal(roomKind('urn:miot-spec-v2:device:outlet:0000A002:lumi-v1:1'), null);
});
