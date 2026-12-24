# @react-native-gpui/loom-motion

Adapter for [`@react-native-loom/motion`](https://github.com/streetwriters/Loom/tree/main/packages/motion) (MIT): provides the native module that `useMotionSource()` reads. It needs the [Loom renderer](https://streetwriters.github.io/react-native-gpui/docs/renderers).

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
npm install @react-native-gpui/loom-motion
```

Loom's own packages are not on npm yet. Name `@react-native-loom/motion` in your app's `peerDependencies`, and react-native-gpui links the copy that belongs to its Loom version when the app is built.

## Usage

The JavaScript API is the package's own.

```tsx
import { useMotionSource } from '@react-native-loom/motion';

const { gravity } = useMotionSource();
```

## On a desktop

Computers have no motion sensors, so gravity, rotation and shake stay 0, as they do on a phone without them. Styles and paints that read them draw as they do for a device at rest.

## Limitations

- The sensors that a few laptops and tablets do have are not read.
- With the Fabric renderer the module builds and does nothing.
- Only macOS is tested. The code for Windows and Linux is the same.

## License

MIT. See [LICENSE](LICENSE). `@react-native-loom/motion` is MIT too.
