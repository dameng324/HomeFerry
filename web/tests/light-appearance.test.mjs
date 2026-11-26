import assert from 'node:assert/strict';
import test from 'node:test';
import { lightAppearance } from '../src/light-appearance.ts';

function rgb(css) {
  return css.match(/\d+/g).map(Number);
}

function luminance(css) {
  const linear = rgb(css).map(value => {
    const channel = value / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2];
}

test('light appearance reflects the warm to cool transition and intensity', () => {
  const warm = rgb(lightAppearance(100, 2700).color);
  const cool = rgb(lightAppearance(100, 6500).color);
  assert.ok(warm[0] > warm[2]);
  assert.ok(cool[2] > cool[0]);
  assert.notDeepEqual(lightAppearance(100, 3200), lightAppearance(100, 3300));
  assert.notDeepEqual(lightAppearance(10, 2700), lightAppearance(100, 2700));
  assert.deepEqual(lightAppearance(null, null), lightAppearance(70, 3500));
});

test('borderless light icon stays legible on the card and hover background', () => {
  const backgrounds = ['rgb(255, 255, 255)', 'rgb(238, 244, 242)'];
  for (const background of backgrounds) {
    const contrast = color => (luminance(background) + 0.05) / (luminance(color) + 0.05);
    assert.ok(contrast('rgb(123, 133, 143)') >= 3);
    for (let brightness = 0; brightness <= 100; brightness += 5) {
      for (let kelvin = 1000; kelvin <= 10000; kelvin += 50) {
        assert.ok(contrast(lightAppearance(brightness, kelvin).color) >= 3);
      }
    }
  }
});
