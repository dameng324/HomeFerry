import type { ApplianceField, ApplianceState } from './api';
import registry from './appliance-models.json';

export function applianceKind(urn: string | null): string | undefined {
  if (urn === null || !Object.hasOwn(registry.models, urn)) return undefined;
  return registry.models[urn as keyof typeof registry.models];
}

const units: Record<string, string> = { percentage: '%', celsius: '°C', seconds: '秒', minutes: '分钟', hours: '小时', meter: 'm', watt: 'W' };
const labels: Record<string, string> = {
  off: '关闭', on: '开启', stopped: '已停止', opening: '打开中', closing: '关闭中', idle: '待机', busy: '运行中',
  playing: '播放中', pause: '已暂停', paused: '已暂停', stop: '已停止', charging: '充电中',
  auto: '自动', sleep: '睡眠', favorite: '最爱', 'straight wind': '直吹', level1: '1 档', level2: '2 档', level3: '3 档',
  completed: '已完成', delay: '预约中', sweeping: '清扫中', mopping: '拖地中', 'go charging': '回充中',
};

export function choiceLabel(value: string) {
  return labels[value.toLowerCase()] ?? value;
}

export function fieldReading(field: ApplianceField) {
  if (field.value === null) return null;
  switch (field.kind) {
    case 'boolean': return field.value ? '开' : '关';
    case 'enum': {
      const choice = field.choices.find(choice => choice.value === field.value);
      return choice ? choiceLabel(choice.label) : `未知（${field.value}）`;
    }
    case 'number': {
      const unit = field.unit && (units[field.unit] ?? field.unit);
      return `${field.value}${unit ? ` ${unit}` : ''}`;
    }
  }
}

export function applianceReadings(state?: ApplianceState, card = false): [string, string | null][] {
  return Object.values(state?.fields ?? {})
    .filter(field => card ? field.card : !field.writable)
    .map(field => [field.label, fieldReading(field)]);
}
