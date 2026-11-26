import type { RoomState } from './api';

export type RoomKind = RoomState['kind'];

export function roomKind(urn: string | null): RoomKind | null {
  switch (urn) {
    case 'urn:miot-spec-v2:device:magnet-sensor:0000A016:lumi-aq2:1': return 'contact';
    case 'urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t1:1':
    case 'urn:miot-spec-v2:device:temperature-humidity-sensor:0000A00A:miaomiaoce-t9:1': return 'climate';
    case 'urn:miot-spec-v2:device:occupancy-sensor:0000A0BF:xiaomi-03:3': return 'presence';
    case 'urn:miot-spec-v2:device:fan:0000A005:dmaker-p8:2': return 'fan';
    case 'urn:miot-spec-v2:device:air-purifier:0000A007:zhimi-m2:1': return 'purifier';
    default: return null;
  }
}

const modes = { auto: '自动', sleep: '睡眠', favorite: '最爱' };
const numberFormat = new Intl.NumberFormat('zh-CN', { maximumFractionDigits: 2 });

function measurement(value: number | null | undefined, unit: string) {
  return typeof value === 'number' && Number.isFinite(value) ? `${numberFormat.format(value)} ${unit}` : null;
}

function binary(value: boolean | null | undefined, truthy: string, falsy: string) {
  return value === true ? truthy : value === false ? falsy : null;
}

export function roomReadings(kind: RoomKind, state?: RoomState): [string, string | null][] {
  switch (kind) {
    case 'contact': {
      const open = state?.kind === 'contact' ? state.open : undefined;
      return [['门窗', binary(open, '已打开', '已关闭')]];
    }
    case 'climate': {
      const values = state?.kind === 'climate' ? state : undefined;
      return [['温度', measurement(values?.temperature, '°C')], ['湿度', measurement(values?.humidity, '%')]];
    }
    case 'presence': {
      const values = state?.kind === 'presence' ? state : undefined;
      return [['人体存在', binary(values?.occupied, '有人', '无人')], ['照度', measurement(values?.illuminance, 'lx')]];
    }
    case 'fan': {
      const values = state?.kind === 'fan' ? state : undefined;
      return [['电源', binary(values?.on, '开', '关')], ['风速', measurement(values?.level, '档')], ['水平摆头', binary(values?.swing, '开', '关')]];
    }
    case 'purifier': {
      const values = state?.kind === 'purifier' ? state : undefined;
      return [
        ['电源', binary(values?.on, '开', '关')],
        ['模式', values?.mode ? modes[values.mode] ?? null : null],
        ['PM2.5', measurement(values?.particulates, 'µg/m³')],
        ['滤芯寿命', measurement(values?.filter_life, '%')],
        ['温度', measurement(values?.temperature, '°C')],
        ['湿度', measurement(values?.humidity, '%')],
      ];
    }
  }
}
