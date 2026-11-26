const tints = [
  { kelvin: 1800, rgb: [158, 65, 10] },
  { kelvin: 3500, rgb: [141, 97, 17] },
  { kelvin: 4800, rgb: [115, 105, 74] },
  { kelvin: 7500, rgb: [46, 86, 148] },
];

export function lightAppearance(brightness?: number | null, kelvin?: number | null) {
  const level = brightness == null ? 0.7 : Math.max(0, Math.min(100, brightness)) / 100;
  const temperature = kelvin == null ? 3500 : Math.max(1800, Math.min(7500, kelvin));
  const upperIndex = tints.findIndex(tint => tint.kelvin >= temperature);
  const upper = tints[upperIndex];
  const lower = tints[Math.max(0, upperIndex - 1)];
  const fraction = upper === lower ? 0 : (temperature - lower.kelvin) / (upper.kelvin - lower.kelvin);
  const tint = lower.rgb.map((channel, index) => channel + fraction * (upper.rgb[index] - channel));
  const weight = 0.4 + 0.6 * level;
  const stroke = tint.map(channel => Math.round(73 + weight * (channel - 73)));
  return { color: `rgb(${stroke.join(', ')})` };
}
