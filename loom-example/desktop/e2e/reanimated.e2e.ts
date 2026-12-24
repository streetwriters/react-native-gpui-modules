import { afterAll, beforeAll, expect, test } from 'vitest';
import {
  expect as desktopExpect,
  type DesktopApp,
} from '@react-native-gpui/testing';
import { closeApp, launch } from './launch';

let app: DesktopApp;

beforeAll(async () => {
  app = await launch('LoomReanimated', { animations: true });
  await desktopExpect(app.getByTestId('slider')).toBeVisible(60000);
  await pause(1000);
}, 90000);
afterAll(closeApp);

const pause = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

/** Presses the button without waiting for what it starts to end. */
const press = async (testID: string) => {
  const [button] = await app.getByTestId(testID).all();
  await app.click(button.tag);
};

/** The frames of the views with these ids that are shown. */
const frames = async (...testIDs: string[]) => {
  const found = [];
  for (const testID of testIDs) {
    found.push(...(await app.getByTestId(testID).all()));
  }
  return found.filter(view => view.visible).map(view => view.frame);
};

/** What `read` gives, again and again for `ms`. */
const during = async <T>(ms: number, read: () => Promise<T>) => {
  const seen: T[] = [];
  const end = Date.now() + ms;
  while (Date.now() < end) seen.push(await read());
  return seen;
};

const between = (values: number[], low: number, high: number) =>
  values.some(value => value > low + 5 && value < high - 5);

test('an animated style moves a view frame by frame', async () => {
  const left = async () => (await frames('slider'))[0].x;
  const start = await left();
  await press('slide');
  const seen = await during(700, left);
  await pause(700);
  expect(between(seen, start, start + 200)).toBe(true);
  expect(await left()).toBeCloseTo(start + 200, 0);
});

test('a CSS transition runs from the commit that changes the style', async () => {
  const width = async () => (await frames('css-box'))[0].width;
  await press('css');
  const seen = await during(700, width);
  await pause(700);
  expect(between(seen, 100, 300)).toBe(true);
  expect(seen.slice(0, -1).every((value, at) => value <= seen[at + 1])).toBe(
    true,
  );
  expect(await width()).toBeCloseTo(300, 0);
});

test('a removed view stays while it fades and the others slide up', async () => {
  const top = async () => (await frames('item-2'))[0].y;
  const before = await top();
  await press('remove');
  const seen = await during(500, async () => ({
    top: await top(),
    exiting: (await app.getByTestId('item-1').all()).length,
  }));
  await pause(900);
  const after = await top();
  expect(before - after).toBeCloseTo(42, 0);
  expect(
    between(
      seen.map(frame => frame.top),
      after,
      before,
    ),
  ).toBe(true);
  expect(seen.at(-1)?.exiting).toBe(1);
  expect(await app.getByTestId('item-1').all()).toHaveLength(0);
});

test('a shared view flies from one screen to the other and back', async () => {
  const widths = async () =>
    (await frames('box-home', 'box-detail')).map(({ width }) => width);
  for (const [from, to] of [
    [80, 200],
    [200, 80],
  ]) {
    expect(await widths()).toContain(from);
    await press('share');
    const seen = await during(700, widths);
    await pause(900);
    expect(between(seen.flat(), 80, 200)).toBe(true);
    expect(await widths()).toContain(to);
  }
});
