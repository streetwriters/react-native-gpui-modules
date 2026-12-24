import { startTransition, useState, ViewTransition } from 'react';
import { Button, StyleSheet, Text, View } from 'react-native';
import { registerViewTransitionClass } from '@react-native-loom/transitions';

registerViewTransitionClass('slow', { duration: 1500, easing: 'linear' });

export function TransitionsPage() {
  const [open, setOpen] = useState(false);
  const [far, setFar] = useState(false);
  const [shown, setShown] = useState(false);
  return (
    <View style={styles.page}>
      <Button
        testID="toggle-style"
        title="Style"
        onPress={() => setOpen(!open)}
      />
      <View
        testID="styled"
        style={[
          styles.box,
          { transition: { duration: 1500, easing: 'linear' } },
          open ? styles.blue : styles.red,
        ]}
      />
      <Button
        testID="toggle-move"
        title="Move"
        onPress={() => startTransition(() => setFar(!far))}
      />
      <View style={[styles.track, far && styles.end]}>
        <ViewTransition name="mover" update="slow">
          <View testID="mover" style={[styles.box, styles.red]} />
        </ViewTransition>
      </View>
      <Button
        testID="toggle-enter"
        title="Enter and leave"
        onPress={() => startTransition(() => setShown(!shown))}
      />
      {shown && (
        <ViewTransition enter="slow" exit="slow">
          <View testID="entering" style={[styles.box, styles.red]}>
            <Text>Here</Text>
          </View>
        </ViewTransition>
      )}
    </View>
  );
}

const styles = StyleSheet.create({
  page: {
    flex: 1,
    padding: 24,
    gap: 16,
    alignItems: 'flex-start',
    backgroundColor: '#ffffff',
  },
  track: { width: 500, alignItems: 'flex-start' },
  end: { alignItems: 'flex-end' },
  box: { width: 80, height: 80 },
  red: { backgroundColor: '#ff0000' },
  blue: { backgroundColor: '#0000ff' },
});
