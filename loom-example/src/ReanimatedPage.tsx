import { useState } from 'react';
import { Pressable, StyleSheet, Text, View } from 'react-native';
import Animated, {
  FadeIn,
  FadeOut,
  LinearTransition,
  SharedTransition,
  SharedTransitionBoundary,
  useAnimatedStyle,
  useSharedValue,
  withTiming,
} from 'react-native-reanimated';

const flight = SharedTransition.duration(1000);

function Button({ name, onPress }: { name: string; onPress: () => void }) {
  return (
    <Pressable testID={name} onPress={onPress} style={styles.button}>
      <Text>{name}</Text>
    </Pressable>
  );
}

export function ReanimatedPage() {
  const x = useSharedValue(0);
  const slide = useAnimatedStyle(() => ({
    transform: [{ translateX: x.value }],
  }));
  const [wide, setWide] = useState(false);
  const [items, setItems] = useState([1, 2, 3]);
  const [detail, setDetail] = useState(false);
  return (
    <View style={styles.page}>
      <View style={styles.buttons}>
        <Button
          name="slide"
          onPress={() => {
            x.value = withTiming(x.value === 0 ? 200 : 0, { duration: 1000 });
          }}
        />
        <Button name="css" onPress={() => setWide(value => !value)} />
        <Button
          name="add"
          onPress={() => setItems(all => [...all, (all.at(-1) ?? 0) + 1])}
        />
        <Button name="remove" onPress={() => setItems(all => all.slice(1))} />
        <Button name="share" onPress={() => setDetail(value => !value)} />
      </View>
      <Animated.View testID="slider" style={[styles.slider, slide]} />
      <Animated.View
        testID="css-box"
        style={[
          styles.css,
          {
            width: wide ? 300 : 100,
            transitionProperty: 'width',
            transitionDuration: 1000,
            transitionTimingFunction: 'linear',
          },
        ]}
      />
      <View style={styles.items}>
        {items.map(item => (
          <Animated.View
            key={item}
            testID={`item-${item}`}
            entering={FadeIn.duration(800)}
            exiting={FadeOut.duration(800)}
            layout={LinearTransition.duration(800)}
            style={styles.row}
          >
            <Text>item {item}</Text>
          </Animated.View>
        ))}
      </View>
      <View style={styles.screens}>
        <SharedTransitionBoundary isActive={!detail}>
          <Animated.View
            testID="box-home"
            sharedTransitionTag="box"
            sharedTransitionStyle={flight}
            style={styles.home}
          />
        </SharedTransitionBoundary>
        {detail ? (
          <View style={styles.detail}>
            <SharedTransitionBoundary isActive>
              <Animated.View
                testID="box-detail"
                sharedTransitionTag="box"
                sharedTransitionStyle={flight}
                style={styles.big}
              />
            </SharedTransitionBoundary>
          </View>
        ) : null}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  page: { flex: 1, padding: 16, gap: 10 },
  buttons: { flexDirection: 'row', gap: 8 },
  button: { padding: 8, borderRadius: 6, backgroundColor: '#dbe4ff' },
  slider: { width: 40, height: 40, backgroundColor: '#2563eb' },
  css: { height: 24, backgroundColor: '#f59e0b' },
  items: { height: 240 },
  row: { height: 36, marginBottom: 6, backgroundColor: '#44aa88' },
  screens: { flex: 1, backgroundColor: '#eeeeee' },
  home: { width: 80, height: 80, backgroundColor: '#7c3aed' },
  detail: {
    position: 'absolute',
    top: 0,
    left: 0,
    right: 0,
    bottom: 0,
    alignItems: 'flex-end',
    backgroundColor: '#dddddd',
  },
  big: { width: 200, height: 200, backgroundColor: '#7c3aed' },
});
