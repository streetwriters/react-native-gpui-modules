import { PNG } from 'pngjs';
import { afterAll, beforeAll, expect, test } from 'vitest';
import {
  expect as desktopExpect,
  type DesktopApp,
} from '@react-native-gpui/testing';
import { closeApp, launch } from './launch';

let app: DesktopApp;

beforeAll(async () => {
  app = await launch('LoomTransitions', { animations: true });
  await desktopExpect(app.getByTestId('styled')).toBeVisible(60000);
}, 90000);
afterAll(closeApp);

/** Presses the button without waiting for what it starts to end. */
const press = async (testID: string) => {
  const [button] = await app.getByTestId(testID).all();
  await app.click(button.tag);
};

const pause = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

/** The left edge and the average red of what is drawn in red. */
const red = async () => {
  const png = PNG.sync.read(await app.screenshot());
  let left = png.width;
  let count = 0;
  for (let index = 0; index < png.data.length; index += 4) {
    const [r, g, b] = png.data.subarray(index, index + 3);
    if (r > 200 && g < 240 && Math.abs(g - b) < 8 && r - g > 12) {
      left = Math.min(left, (index / 4) % png.width);
      count++;
    }
  }
  return { left, count, width: png.width };
};

test('a transition style runs between two styles', async () => {
  const colour = async () => {
    const png = PNG.sync.read(await app.getByTestId('styled').screenshot());
    const middle = (Math.floor(png.height / 2) * png.width + png.width / 2) * 4;
    return [png.data[middle], png.data[middle + 2]];
  };
  expect(await colour()).toEqual([255, 0]);
  await press('toggle-style');
  await pause(600);
  const [r, b] = await colour();
  expect(r > 20 && r < 235 && b > 20 && b < 235).toBe(true);
  await pause(1300);
  expect(await colour()).toEqual([0, 255]);
});

test('a named view moves from its old place to its new one', async () => {
  const start = await red();
  await press('toggle-move');
  await pause(600);
  const middle = await red();
  await pause(1500);
  const end = await red();
  expect(middle.left).toBeGreaterThan(start.left + 20);
  expect(middle.left).toBeLessThan(end.left - 20);
});

test('a view that is removed fades out where it was', async () => {
  const without = await red();
  await press('toggle-enter');
  await pause(1900);
  const shown = await red();
  expect(shown.count).toBeGreaterThan(without.count * 1.5);
  await press('toggle-enter');
  await pause(500);
  expect((await red()).count).toBeGreaterThan(without.count * 1.5);
  await pause(1500);
  expect((await red()).count).toBeLessThan(without.count * 1.1);
});
