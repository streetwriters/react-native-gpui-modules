import { useMotionSource } from '@react-native-loom/motion';
import { StyleSheet, Text, View } from 'react-native';

export function MotionPage() {
  const { gravity } = useMotionSource();
  return (
    <View style={styles.page}>
      <Text>A desktop has no motion sensors, so the square stays level.</Text>
      <View
        testID="level"
        style={[styles.box, { transform: [{ translateX: gravity.x.mul(10) }] }]}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  page: { flex: 1, padding: 24, gap: 16, backgroundColor: '#ffffff' },
  box: { width: 80, height: 80, backgroundColor: '#ff0000' },
});
