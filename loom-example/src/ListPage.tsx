import { useCallback, useRef, useState } from 'react';
import { Button, RefreshControl, StyleSheet, Text, View } from 'react-native';
import { LoomList, type LoomListHandle } from '@react-native-loom/list';

type Row = { id: string; title: string; sticky: boolean };

const rows: Row[] = Array.from({ length: 2000 }, (_, index) => ({
  id: String(index),
  title: index % 50 === 0 ? `Section ${index / 50}` : `Row ${index}`,
  sticky: index % 50 === 0,
}));

const short = (name: string): Row[] =>
  Array.from({ length: 6 }, (_, index) => ({
    id: `${name}${index}`,
    title: `${name} ${index}`,
    sticky: false,
  }));

const keyOf = (row: Row) => row.id;

export function ListPage() {
  const list = useRef<LoomListHandle>(null);
  const reorder = useRef<LoomListHandle>(null);
  const [offset, setOffset] = useState(0);
  const [refreshing, setRefreshing] = useState(false);
  const [data, setData] = useState(() => short('Item'));
  const renderRow = useCallback(
    ({ item }: { item: Row }) => (
      <View style={[styles.row, item.sticky && styles.sticky]}>
        <Text>{item.title}</Text>
      </View>
    ),
    [],
  );
  return (
    <View style={styles.page}>
      <View style={styles.bar}>
        <Button
          testID="jump"
          title="Jump to 1000"
          onPress={() => list.current?.scrollToIndex({ index: 1000 })}
        />
        <Button
          testID="refresh"
          title="Refresh"
          onPress={() => setRefreshing(!refreshing)}
        />
        <Text testID="offset">{Math.round(offset)}</Text>
        <Text testID="order">{data.map(row => row.title).join(',')}</Text>
      </View>
      <View style={styles.lists}>
        <LoomList
          ref={list}
          testID="list"
          style={styles.list}
          data={rows}
          keyExtractor={keyOf}
          renderItem={renderRow}
          isStickyItem={row => row.sticky}
          onScroll={event => setOffset(event.nativeEvent.contentOffset.y)}
          scrollEventThrottle={16}
          refreshControl={
            <RefreshControl
              refreshing={refreshing}
              onRefresh={() => setRefreshing(true)}
            />
          }
        />
        <LoomList
          ref={reorder}
          testID="reorder"
          style={styles.list}
          data={data}
          keyExtractor={keyOf}
          renderItem={renderRow}
          reorderable
          onReorder={({ fromIndex, toIndex }) => {
            setData(rowsNow => {
              const next = [...rowsNow];
              next.splice(toIndex, 0, ...next.splice(fromIndex, 1));
              return next;
            });
            reorder.current?.settleReorder(true);
          }}
        />
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  page: { flex: 1, padding: 16, gap: 12, backgroundColor: '#ffffff' },
  bar: { flexDirection: 'row', gap: 16, alignItems: 'center' },
  lists: { flex: 1, flexDirection: 'row', gap: 16 },
  list: { flex: 1, backgroundColor: '#fafafa' },
  row: { height: 40, paddingHorizontal: 12, justifyContent: 'center' },
  sticky: { backgroundColor: '#dbe4ff' },
});
