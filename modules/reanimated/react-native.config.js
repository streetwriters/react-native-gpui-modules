module.exports = {
  dependency: {
    platforms: {
      desktop: {
        cmake: 'desktop',
        cppProvider: 'create_gpui_reanimated_module',
        componentCodegenPackage: 'react-native-reanimated',
        componentSourcePackage: 'react-native-reanimated',
        componentDescriptors: [
          'REASharedTransitionBoundaryComponentDescriptor',
        ],
        componentHeaders: [
          'react/renderer/components/rnreanimated/REASharedTransitionBoundaryComponentDescriptor.h',
        ],
        componentIncludeDirs: ['Common/NativeView'],
        componentSources: [
          'Common/NativeView/react/renderer/components/rnreanimated/REASharedTransitionBoundaryShadowNode.cpp',
        ],
      },
    },
  },
};
