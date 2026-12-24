# loom-example

The example app of the modules for the [Loom renderer](https://streetwriters.github.io/react-native-gpui/docs/renderers): [`loom-paint`](../modules/loom-paint), [`loom-transitions`](../modules/loom-transitions), [`loom-list`](../modules/loom-list) and [`loom-motion`](../modules/loom-motion). It is an app of its own because a renderer is chosen for a whole app, and because Loom needs React Native 0.89. A page and a spec cover [`reanimated`](../modules/reanimated) on Loom too.

It is not one of the repository's npm workspaces until the 0.89 packages of react-native-gpui are published.

## Tests

The e2e specs in `desktop/e2e` cover each module. The app builds into the shared `target/` at the repository root.

```sh
npx react-native run-desktop --features test-driver --no-launch
RN_GPUI_TEST_BINARY=../target/debug/loom-example npm run test:e2e
```
