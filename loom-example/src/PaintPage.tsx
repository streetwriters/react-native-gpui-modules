import { useState } from 'react';
import { Button, StyleSheet, Text, View } from 'react-native';
import {
  above,
  arc,
  bleed,
  circle,
  clock,
  group,
  line,
  linear,
  paint,
  path,
  radial,
  roundRect,
  sweep,
  text,
  toImage,
  warp,
} from '@react-native-loom/paint';

const solid = paint(({ w, h }) => [
  roundRect({ w, h, radius: 12, fill: '#ff0000' }),
]);

const gradients = paint(({ w, h }) => [
  roundRect({
    w,
    h,
    radius: 12,
    fill: linear([0, 0], [w, 0], ['#ff0000', '#0000ff']),
  }),
  circle({
    x: 40,
    y: 40,
    radius: 24,
    fill: radial([40, 40], 24, ['#ffffff', '#ffffff00']),
  }),
  circle({
    x: 110,
    y: 40,
    radius: 24,
    fill: sweep([110, 40], ['#ffee00', '#00ffcc', '#ffee00']),
  }),
]);

const shapes = paint(() => [
  bleed(16),
  roundRect({
    x: 8,
    y: 8,
    w: 60,
    h: 44,
    radius: [4, 20, 4, 20],
    fill: '#ffffff',
    stroke: { color: '#4f46e5', width: 3 },
    shadow: { color: '#00000066', blur: 10, dy: 4 },
  }),
  arc({
    x: 110,
    y: 30,
    radius: 22,
    start: -90,
    sweep: 250,
    center: true,
    fill: '#10b981',
  }),
  path({
    d: 'M150 50 Q165 0 180 50 T210 50',
    stroke: { color: '#ec4899', width: 4, cap: 'round', join: 'round' },
  }),
  line({
    x0: 8,
    y0: 66,
    x1: 210,
    y1: 66,
    stroke: { color: '#111111', width: 1 },
  }),
  group({ translate: [20, 74], rotate: 4 }, [
    text({
      text: 'Drawn text',
      x: 0,
      y: 14,
      size: 14,
      weight: 700,
      fill: '#111111',
    }),
  ]),
]);

const spinner = paint(({ w, h }) => [
  arc({
    x: w.div(2),
    y: h.div(2),
    radius: 24,
    start: clock.mul(180),
    sweep: 270,
    stroke: { color: '#4f46e5', width: 5, cap: 'round' },
  }),
]);

const over = paint(({ w, h }) => [
  above([roundRect({ w, h: h.div(2), fill: '#00ff00' })]),
]);

export function PaintPage() {
  const [presses, setPresses] = useState(0);
  const [image, setImage] = useState('');
  const [target] = useState(() =>
    paint(({ w, h }) => [
      roundRect({ w, h, radius: 8, fill: '#e5e7eb' }),
      circle({
        x: 30,
        y: 30,
        radius: 20,
        fill: '#f59e0b',
        onPress: () => setPresses(count => count + 1),
      }),
    ]),
  );
  return (
    <View style={styles.page}>
      <View style={styles.row}>
        <View testID="solid" style={styles.box} paint={solid} />
        <View testID="gradients" style={styles.box} paint={gradients} />
        <View testID="over" style={[styles.box, styles.red]} paint={over}>
          <Text>Covered above</Text>
        </View>
      </View>
      <View style={styles.row}>
        <View testID="shapes" style={styles.wide} paint={shapes} />
        <View testID="spinner" style={styles.box} paint={spinner} />
      </View>
      <View style={styles.row}>
        <View
          testID="pixelated"
          style={[styles.box, styles.split]}
          warp={warp.pixelate({ size: 40 })}
        >
          <View style={styles.half} />
        </View>
        <View
          testID="curled"
          style={[styles.box, styles.red]}
          warp={warp.curl({ fold: 80, radius: 12 })}
        />
        <View
          testID="rippled"
          style={[styles.box, styles.split]}
          warp={warp.ripple({ amplitude: 6, phase: clock.mul(4) })}
        >
          <View style={styles.half} />
        </View>
      </View>
      <View style={styles.row}>
        <View testID="pressable" style={styles.small} paint={target} />
        <Text testID="presses">{presses}</Text>
        <Button
          testID="export"
          title="Export"
          onPress={() =>
            toImage(gradients, { width: 160, height: 80, scale: 2 }).then(
              ({ uri }) => setImage(uri),
              error => setImage(String(error)),
            )
          }
        />
        <Text testID="image">{image}</Text>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  page: { flex: 1, padding: 24, gap: 24, backgroundColor: '#ffffff' },
  row: { flexDirection: 'row', gap: 24, alignItems: 'center' },
  box: { width: 160, height: 80 },
  wide: { width: 220, height: 100 },
  small: { width: 60, height: 60 },
  red: { backgroundColor: '#ff0000' },
  split: { backgroundColor: '#0000ff', overflow: 'hidden' },
  half: { width: 80, height: 80, backgroundColor: '#ff0000' },
});
