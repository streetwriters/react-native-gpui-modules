import type { ComponentType } from 'react';
import { ListPage } from './ListPage';
import { MotionPage } from './MotionPage';
import { PaintPage } from './PaintPage';
import { ReanimatedPage } from './ReanimatedPage';
import { TransitionsPage } from './TransitionsPage';

export const pages: { name: string; Page: ComponentType }[] = [
  { name: 'Paint', Page: PaintPage },
  { name: 'Transitions', Page: TransitionsPage },
  { name: 'List', Page: ListPage },
  { name: 'Motion', Page: MotionPage },
  { name: 'Reanimated', Page: ReanimatedPage },
];
