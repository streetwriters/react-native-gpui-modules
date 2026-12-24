import { afterAll, beforeAll, expect, test } from 'vitest';
import {
  expect as desktopExpect,
  type DesktopApp,
} from '@react-native-gpui/testing';
import { closeApp, launch } from './launch';

let app: DesktopApp;

beforeAll(async () => {
  app = await launch('LoomList');
  await desktopExpect(app.getByText('Row 1')).toBeVisible(60000);
}, 90000);
afterAll(closeApp);

const offset = async () =>
  Number(await app.getByTestId('offset').textContent());

test('scrolling places the rows that come into view', async () => {
  const [list] = await app.getByTestId('list').all();
  await app.scroll(list.tag, 0, -1200);
  await expect.poll(offset).toBe(1200);
  await desktopExpect(app.getByText('Row 32')).toBeVisible();
});

test('a sticky row stays at the start of the list', async () => {
  const [list] = await app.getByTestId('list').all();
  const [section] = await app.getByText('Section 0').all();
  // Its text is in the middle of a row of 40.
  const middle = section.frame.y + section.frame.height / 2;
  expect(middle - list.frame.y).toBeCloseTo(20, 0);
});

test('the list goes to a row far away', async () => {
  await app.getByTestId('jump').click();
  await desktopExpect(app.getByText('Row 1001')).toBeVisible();
});

test('a dragged row takes the place it is dropped on', async () => {
  // It changes places with a row once its middle is past that row's.
  await app.getByText('Item 0').dragTo(app.getByText('Item 3'));
  await expect
    .poll(() => app.getByTestId('order').textContent())
    .toBe('Item 1,Item 2,Item 0,Item 3,Item 4,Item 5');
});
