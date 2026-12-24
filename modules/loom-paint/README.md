# @react-native-gpui/loom-paint

Adapter for [`@react-native-loom/paint`](https://github.com/streetwriters/Loom/tree/main/packages/paint) (MIT): draws the `paint` and `warp` props of a `View`: shapes, gradients, shadows and text behind or in front of its children, and effects over the whole view. It needs the [Loom renderer](https://streetwriters.github.io/react-native-gpui/docs/renderers).

Part of [react-native-gpui](https://github.com/streetwriters/react-native-gpui), React Native for macOS, Windows and Linux.

## Install

Turn the renderer on in `desktop/desktop.json`:

```json
{
  "renderer": "loom"
}
```

Then install the adapter next to the package:

```sh
npm install @react-native-gpui/loom-paint
```

Loom's own packages are not on npm yet. Name `@react-native-loom/paint` in your app's `peerDependencies`, and react-native-gpui links the copy that belongs to its Loom version when the app is built.

## Usage

The JavaScript API is the package's own.

```tsx
import { View } from 'react-native';
import {
  circle,
  linear,
  paint,
  roundRect,
  warp,
} from '@react-native-loom/paint';

const badge = paint(({ w, h }) => [
  roundRect({
    w,
    h,
    radius: 12,
    fill: linear([0, 0], [w, h], ['#4f46e5', '#ec4899']),
  }),
  circle({
    x: 24,
    y: 24,
    radius: 8,
    fill: 'white',
    shadow: { color: '#0008', blur: 6 },
  }),
]);

<View
  style={{ width: 200, height: 80 }}
  paint={badge}
  warp={warp.wave({ amplitude: 3 })}
/>;
```

## What is drawn

GPUI draws everything: no other 2D library is added to the app. Rectangles, circles, ovals, lines, arcs, paths and text take solid colours and linear, radial and sweep gradients, strokes, shadows, opacity and the `plus`, `screen` and `multiply` blend modes; groups move, scale, turn, fade and clip what is in them. Every `warp` works, `curl` included. Presses reach the handlers of a shape, and values that change by themselves redraw their view on each frame, or at its `fps`.

`toImage` writes a PNG or JPEG into the system's temporary folder on every platform.

## Limitations

- A drawing or a `bleed` that reaches outside a view with `overflow: 'hidden'` is clipped to the view.
- The stroke of a `text` is not drawn; its fill, gradient and shadow are.
- An exported image uses the `screen` blend mode where the drawing asks for `plus`.
- With the Fabric renderer the module builds and does nothing.
- Only macOS is tested. The code for Windows and Linux is the same.

## License

MIT. See [LICENSE](LICENSE). `@react-native-loom/paint` is MIT too.
