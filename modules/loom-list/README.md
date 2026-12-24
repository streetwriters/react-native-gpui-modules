# @react-native-gpui/loom-list

Adapter for [`@react-native-loom/list`](https://github.com/streetwriters/Loom/tree/main/packages/list) (MIT): is the scroll view under `LoomList`, a list whose rows are recycled and placed without JavaScript. It needs the [Loom renderer](https://streetwriters.github.io/react-native-gpui/docs/renderers).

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
npm install @react-native-gpui/loom-list
```

Loom's own packages are not on npm yet. Name `@react-native-loom/list` in your app's `peerDependencies`, and react-native-gpui links the copy that belongs to its Loom version when the app is built.

## Usage

The JavaScript API is the package's own.

```tsx
import { Text } from 'react-native';
import { LoomList } from '@react-native-loom/list';

<LoomList
  data={items}
  keyExtractor={item => item.id}
  renderItem={({ item }) => <Text>{item.title}</Text>}
/>;
```

## What works

Wheel, touchpad and scroll bar scrolling with core's scroll view, `scrollTo` methods, edge corrections that keep what is in view in place, sticky rows, `snapToInterval`, `snapToOffsets`, `snapToItems` and `pagingEnabled`, horizontal lists, right-to-left layouts, and the scroll events of a `ScrollView`.

**Reordering.** With `reorderable`, press a row and move the pointer: the row follows it, and the list scrolls when it comes near an end. Lists with the same `reorderGroup` exchange rows. There is no long press, because dragging with a mouse does not scroll.

**Refreshing.** `refreshControl` shows its indicator while `refreshing` is set. Two fingers on a touchpad pull the list to refresh it on macOS; a mouse wheel does not.

## Limitations

- While a row is over another list, an outline stands in for it.
- `refreshControl`'s `title` is not shown.
- With the Fabric renderer the module builds and does nothing.
- Only macOS is tested. The code for Windows and Linux is the same.

## License

MIT. See [LICENSE](LICENSE). `@react-native-loom/list` is MIT too.
