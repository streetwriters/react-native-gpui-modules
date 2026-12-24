import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { PNG } from 'pngjs';
import { afterAll, beforeAll, expect, test } from 'vitest';
import {
  expect as desktopExpect,
  type DesktopApp,
} from '@react-native-gpui/testing';
import { closeApp, launch } from './launch';

let app: DesktopApp;

beforeAll(async () => {
  app = await launch('LoomPaint');
  await desktopExpect(app.getByTestId('solid')).toBeVisible(60000);
}, 90000);
afterAll(closeApp);

const picture = async (testID: string) =>
  PNG.sync.read(await app.getByTestId(testID).screenshot());

/** The colour at a part of the width and the height. */
const at = (png: PNG, x: number, y: number) => {
  const index =
    (Math.floor(png.height * y) * png.width + Math.floor(png.width * x)) * 4;
  return [...png.data.subarray(index, index + 3)];
};

const near = (color: number[], expected: number[], by = 40) =>
  color.every((value, index) => Math.abs(value - expected[index]) <= by);

test('shapes fill with a colour or a gradient', async () => {
  const solid = await picture('solid');
  expect(near(at(solid, 0.5, 0.5), [255, 0, 0])).toBe(true);
  // The corners are round.
  expect(near(at(solid, 0.005, 0.01), [255, 255, 255])).toBe(true);
  const gradients = await picture('gradients');
  expect(near(at(gradients, 0.01, 0.5), [255, 0, 0])).toBe(true);
  expect(near(at(gradients, 0.98, 0.5), [0, 0, 255])).toBe(true);
  expect(near(at(gradients, 0.25, 0.5), [255, 255, 255])).toBe(true);
});

test('a drawing can lie in front of the children', async () => {
  const over = await picture('over');
  expect(near(at(over, 0.5, 0.25), [0, 255, 0])).toBe(true);
  expect(near(at(over, 0.5, 0.75), [255, 0, 0])).toBe(true);
});

test('a drawing that reads the clock keeps moving', async () => {
  const before = await picture('spinner');
  await new Promise(resolve => setTimeout(resolve, 200));
  const after = await picture('spinner');
  expect(before.data.equals(after.data)).toBe(false);
});

test('a warp moves the pixels of the whole view', async () => {
  const pixelated = await picture('pixelated');
  expect(near(at(pixelated, 0.4, 0.5), [255, 0, 0])).toBe(true);
  expect(near(at(pixelated, 0.6, 0.5), [0, 0, 255])).toBe(true);
  const curled = await picture('curled');
  expect(near(at(curled, 0.2, 0.5), [255, 0, 0])).toBe(true);
  expect(near(at(curled, 0.95, 0.5), [255, 255, 255])).toBe(true);
});

test('a press reaches the shape under it', async () => {
  await app.getByTestId('pressable').click();
  await desktopExpect(app.getByTestId('presses')).toHaveText('1');
});

test('a drawing is exported as an image', async () => {
  await app.getByTestId('export').click();
  await expect
    .poll(() => app.getByTestId('image').textContent())
    .toMatch(/^file:/);
  const uri = await app.getByTestId('image').textContent();
  const png = PNG.sync.read(readFileSync(fileURLToPath(uri)));
  expect([png.width, png.height]).toEqual([320, 160]);
  expect(near(at(png, 0.01, 0.5), [255, 0, 0])).toBe(true);
});
