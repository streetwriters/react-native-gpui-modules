import { AppRegistry } from 'react-native';
import App from './App';
import { name as appName } from './app.json';
import { pages } from './src/pages';

AppRegistry.registerComponent(appName, () => App);

// Pages the e2e specs open on their own, by `RN_GPUI_MODULE`.
for (const { name, Page } of pages) {
  AppRegistry.registerComponent(`Loom${name}`, () => Page);
}
