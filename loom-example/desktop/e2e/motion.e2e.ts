import { afterAll, expect, test } from 'vitest';
import { expect as desktopExpect } from '@react-native-gpui/testing';
import { closeApp, launch } from './launch';

afterAll(closeApp);

test('a style that reads the motion of the device is at rest', async () => {
  const app = await launch('LoomMotion');
  await desktopExpect(app.getByTestId('level')).toBeVisible(60000);
  const [level] = await app.getByTestId('level').all();
  expect(level.frame.x).toBe(24);
}, 90000);
