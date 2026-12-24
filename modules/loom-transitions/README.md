# @react-native-gpui/loom-transitions

Adapter for [`@react-native-loom/transitions`](https://github.com/streetwriters/Loom/tree/main/packages/transitions) (MIT): animates the `transition` style and React's `<ViewTransition>`. It needs the [Loom renderer](https://streetwriters.github.io/react-native-gpui/docs/renderers).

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
npm install @react-native-gpui/loom-transitions
```

Loom's own packages are not on npm yet. Name `@react-native-loom/transitions` in your app's `peerDependencies`, and react-native-gpui links the copy that belongs to its Loom version when the app is built.

## Usage

The JavaScript API is the package's own.

```tsx
import { View } from 'react-native';
import '@react-native-loom/transitions';

<View style={{ opacity: open ? 1 : 0, transition: { opacity: 200 } }} />;
```

## What is animated

`transition` styles run as they do on iOS and Android. In a `<ViewTransition>`, a name on both sides of an update moves and resizes from its old place to its new one, a new name fades in and an old one fades out where it was. When two different views share a name, they cross-fade on the way. The timing comes from `registerViewTransitionClass`. With the system's reduced motion setting on, nothing moves.

## Limitations

- A view that changes size is scaled from its old size without a cross-fade: one view is on screen, not a picture of the old one and the new one.
- With the Fabric renderer the module builds and does nothing.
- Only macOS is tested. The code for Windows and Linux is the same.

## License

MIT. See [LICENSE](LICENSE). `@react-native-loom/transitions` is MIT too.
