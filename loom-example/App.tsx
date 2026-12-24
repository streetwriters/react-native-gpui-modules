import { useState } from 'react';
import { Pressable, StyleSheet, Text, View } from 'react-native';
import { pages } from './src/pages';

export default function App() {
  const [selected, setSelected] = useState(0);
  const { Page } = pages[selected];
  return (
    <View style={styles.app}>
      <View style={styles.sidebar}>
        {pages.map(({ name }, index) => (
          <Pressable
            key={name}
            onPress={() => setSelected(index)}
            style={[styles.item, index === selected && styles.selected]}
          >
            <Text style={styles.label}>{name}</Text>
          </Pressable>
        ))}
      </View>
      <View style={styles.page}>
        <Page />
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  app: { flex: 1, flexDirection: 'row', backgroundColor: '#ffffff' },
  sidebar: { width: 180, paddingVertical: 8, backgroundColor: '#f2f2f4' },
  item: { paddingHorizontal: 16, paddingVertical: 10 },
  selected: { backgroundColor: '#dbe4ff' },
  label: { color: '#111111' },
  page: { flex: 1 },
});
