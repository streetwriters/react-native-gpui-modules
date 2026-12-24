if(NOT RN_GPUI_PROJECT_ROOT)
  message(FATAL_ERROR
    "@react-native-gpui/reanimated was added by the platform; RN_GPUI_PROJECT_ROOT must be set by its build.rs")
endif()
set(_gpui_app_root "${RN_GPUI_PROJECT_ROOT}")
find_program(_gpui_node node REQUIRED)
execute_process(
  COMMAND "${_gpui_node}" -e "process.stdout.write(require.resolve('react-native-reanimated/package.json', {paths: [process.argv[1]]}))" "${_gpui_app_root}"
  RESULT_VARIABLE _reanimated_resolve_result
  OUTPUT_VARIABLE _reanimated_package_json
  OUTPUT_STRIP_TRAILING_WHITESPACE)
if(NOT _reanimated_resolve_result EQUAL 0 OR NOT EXISTS "${_reanimated_package_json}")
  message(FATAL_ERROR "react-native-reanimated could not be resolved from ${_gpui_app_root}")
endif()
get_filename_component(_reanimated_root "${_reanimated_package_json}" DIRECTORY)
execute_process(
  COMMAND "${_gpui_node}" -e "process.stdout.write(require.resolve('react-native/package.json', {paths: [process.argv[1]]}))" "${_gpui_app_root}"
  RESULT_VARIABLE _react_native_resolve_result
  OUTPUT_VARIABLE _react_native_package_json
  OUTPUT_STRIP_TRAILING_WHITESPACE)
if(NOT _react_native_resolve_result EQUAL 0 OR NOT EXISTS "${_react_native_package_json}")
  message(FATAL_ERROR "react-native could not be resolved from ${_gpui_app_root}")
endif()
get_filename_component(_react_native_root "${_react_native_package_json}" DIRECTORY)
execute_process(
  COMMAND "${_gpui_node}" -e "process.stdout.write(require.resolve('react-native-worklets/package.json', {paths: [process.argv[1]]}))" "${_gpui_app_root}"
  RESULT_VARIABLE _worklets_resolve_result
  OUTPUT_VARIABLE _worklets_package_json
  OUTPUT_STRIP_TRAILING_WHITESPACE)
if(NOT _worklets_resolve_result EQUAL 0 OR NOT EXISTS "${_worklets_package_json}")
  message(FATAL_ERROR "react-native-worklets could not be resolved from ${_gpui_app_root}")
endif()
get_filename_component(_worklets_root "${_worklets_package_json}" DIRECTORY)
set(_reanimated_common "${_reanimated_root}/Common/cpp")
set(_worklets_common "${_worklets_root}/Common/cpp")
if(NOT EXISTS "${_reanimated_common}/reanimated/NativeModules/ReanimatedModuleProxy.h")
  message(FATAL_ERROR "react-native-reanimated 4.9.x was not found in ${_gpui_app_root} or any ancestor node_modules directory")
endif()
execute_process(
  COMMAND "${_gpui_node}" -e "process.stdout.write(require.resolve('@react-native-gpui/worklets/package.json', {paths: [process.argv[1]]}))" "${_gpui_app_root}"
  RESULT_VARIABLE _gpui_worklets_resolve_result
  OUTPUT_VARIABLE _gpui_worklets_package_json
  OUTPUT_STRIP_TRAILING_WHITESPACE)
if(NOT _gpui_worklets_resolve_result EQUAL 0 OR NOT EXISTS "${_gpui_worklets_package_json}")
  message(FATAL_ERROR "@react-native-gpui/worklets could not be resolved from ${_gpui_app_root}")
endif()
get_filename_component(_gpui_worklets_root "${_gpui_worklets_package_json}" DIRECTORY)
if(NOT EXISTS "${_worklets_common}/worklets/Compat/StableApi.h")
  message(FATAL_ERROR "react-native-worklets 0.15.x is required by GPUI Reanimated")
endif()

# Upstream's C++ does not build with MSVC or on Linux as published; compile
# patched copies in the build tree and leave node_modules untouched. Worklets
# is patched here too because Reanimated includes its headers.
set(_reanimated_patch "${CMAKE_CURRENT_LIST_DIR}/patches/react-native-reanimated-4.9.0.patch")
set(_worklets_patch "${_gpui_worklets_root}/desktop/patches/react-native-worklets-0.15.0.patch")
# Loom has no shadow tree for Reanimated's layout animations to rewrite. Its own
# adapter runs them, with its versions of the files that start them.
if(LOOM_RENDERER)
  execute_process(
    COMMAND "${_gpui_node}" -e "process.stdout.write(require.resolve('react-native-loom/package.json', {paths: [process.argv[1]]}))" "${_gpui_app_root}"
    RESULT_VARIABLE _loom_resolve_result
    OUTPUT_VARIABLE _loom_package_json
    OUTPUT_STRIP_TRAILING_WHITESPACE)
  if(NOT _loom_resolve_result EQUAL 0 OR NOT EXISTS "${_loom_package_json}")
    message(FATAL_ERROR "react-native-loom could not be resolved from ${_gpui_app_root}")
  endif()
  get_filename_component(_loom_root "${_loom_package_json}" DIRECTORY)
  file(READ "${_reanimated_package_json}" _reanimated_manifest)
  string(JSON _reanimated_version GET "${_reanimated_manifest}" version)
  set(_loom_adapter "${_loom_root}/adapters/reanimated")
  set(_reanimated_replacements "${_loom_adapter}/patched/${_reanimated_version}")
  if(NOT EXISTS "${_reanimated_replacements}")
    message(FATAL_ERROR "Loom has no adapter for react-native-reanimated ${_reanimated_version}; see ${_loom_adapter}/supported.json")
  endif()
endif()
foreach(_patched reanimated worklets)
  execute_process(
    COMMAND "${_gpui_node}" "${_gpui_worklets_root}/desktop/patch-sources.mjs"
      "${_${_patched}_root}" "${_${_patched}_patch}"
      "${CMAKE_BINARY_DIR}/rn-gpui-patched/react-native-${_patched}"
      ${_${_patched}_replacements}
    RESULT_VARIABLE _patch_result
    OUTPUT_VARIABLE _${_patched}_common
    ERROR_VARIABLE _patch_error
    OUTPUT_STRIP_TRAILING_WHITESPACE)
  if(NOT _patch_result EQUAL 0)
    message(FATAL_ERROR "${_patch_error}")
  endif()
endforeach()
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
  "${_reanimated_patch}" "${_worklets_patch}"
  "${_reanimated_package_json}" "${_worklets_package_json}")

# Match the static feature-flag definition normally supplied by Reanimated's
# CocoaPods/Gradle builds. Without this, FeatureFlags.h silently treats every
# flag as false, including defaults which change how animated props are
# committed through Fabric. Loom applies animated props through React Native's
# animation backend.
execute_process(
  COMMAND "${_gpui_node}" -e
    "const fs=require('fs'); const flags=JSON.parse(fs.readFileSync(process.argv[1],'utf8')); const app=JSON.parse(fs.readFileSync(process.argv[2],'utf8')); Object.assign(flags, app.reanimated?.staticFeatureFlags ?? {}); if(process.argv[3]) Object.assign(flags, {USE_ANIMATION_BACKEND: true, FORCE_REACT_RENDER_FOR_SETTLED_ANIMATIONS: false}); if(process.platform==='darwin' && !Object.hasOwn(app.reanimated?.staticFeatureFlags ?? {}, 'IOS_SYNCHRONOUSLY_UPDATE_UI_PROPS')) flags.IOS_SYNCHRONOUSLY_UPDATE_UI_PROPS=true; if(process.platform==='linux' && !Object.hasOwn(app.reanimated?.staticFeatureFlags ?? {}, 'LINUX_SYNCHRONOUSLY_UPDATE_UI_PROPS')) flags.LINUX_SYNCHRONOUSLY_UPDATE_UI_PROPS=true; process.stdout.write(Object.entries(flags).map(([key,value])=>'['+key+':'+value+']').join(''));"
    "${_reanimated_root}/src/featureFlags/staticFlags.json"
    "${_gpui_app_root}/package.json"
    ${_loom_adapter}
  RESULT_VARIABLE _reanimated_flags_result
  OUTPUT_VARIABLE _reanimated_feature_flags
  OUTPUT_STRIP_TRAILING_WHITESPACE
)
if(NOT _reanimated_flags_result EQUAL 0 OR _reanimated_feature_flags STREQUAL "")
  message(FATAL_ERROR "Failed to load Reanimated static feature flags for GPUI")
endif()

execute_process(
  COMMAND "${_gpui_node}" "${_react_native_root}/scripts/generate-codegen-artifacts.js"
    --path "${_reanimated_root}"
    --targetPlatform ios
    --outputPath "${_gpui_app_root}/desktop/build/codegen"
    --source library
  RESULT_VARIABLE _reanimated_codegen_result
)
if(NOT _reanimated_codegen_result EQUAL 0)
  message(FATAL_ERROR "React Native codegen failed while configuring GPUI Reanimated")
endif()
set(_rn_codegen "${_gpui_app_root}/desktop/build/codegen/build/generated/ios/ReactCodegen")

file(GLOB_RECURSE _reanimated_sources CONFIGURE_DEPENDS "${_reanimated_common}/reanimated/*.cpp")
if(LOOM_RENDERER)
  file(GLOB _loom_sources CONFIGURE_DEPENDS "${_loom_adapter}/cpp/*.cpp")
  list(APPEND _reanimated_sources ${_loom_sources})
  set_property(GLOBAL APPEND PROPERTY RN_GPUI_APP_CPP_INCLUDE_DIRS "${_loom_adapter}/cpp")
  if(WIN32)
    set_property(GLOBAL APPEND PROPERTY RN_GPUI_APP_CPP_INCLUDE_DIRS "${CMAKE_CURRENT_LIST_DIR}/windows")
  endif()
  set_property(GLOBAL APPEND PROPERTY RN_GPUI_APP_CPP_DEFINITIONS
    "LOOM_REANIMATED_GE_4_8=1"
    "LOOM_REANIMATED_GE_4_9=1")
endif()
set_property(GLOBAL APPEND PROPERTY RN_GPUI_APP_CPP_SOURCES
  ${_reanimated_sources}
  "${CMAKE_CURRENT_LIST_DIR}/cpp/GPUIReanimatedModule.cpp")
set_property(GLOBAL APPEND PROPERTY RN_GPUI_APP_CPP_INCLUDE_DIRS
  "${_reanimated_common}"
  "${_reanimated_root}"
  "${_worklets_common}"
  "${_rn_codegen}"
  "${_gpui_worklets_root}/desktop/cpp")
set_property(GLOBAL APPEND PROPERTY RN_GPUI_APP_CPP_DEFINITIONS
  "REANIMATED_VERSION=4.9.0"
  "REANIMATED_FEATURE_FLAGS=\"${_reanimated_feature_flags}\"")
