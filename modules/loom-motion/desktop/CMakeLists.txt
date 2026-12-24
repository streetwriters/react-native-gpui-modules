set(_loom_motion_sources "${CMAKE_CURRENT_LIST_DIR}/cpp/LoomMotionDesktop.cpp")
# A Fabric build has none of it: the entry points are there and do nothing.
if(LOOM_RENDERER)
  if(NOT RN_GPUI_PROJECT_ROOT)
    message(FATAL_ERROR
      "@react-native-gpui/loom-motion was added by the platform; RN_GPUI_PROJECT_ROOT must be set by its build.rs")
  endif()
  find_program(_gpui_node node REQUIRED)
  execute_process(
    COMMAND "${_gpui_node}" -e "process.stdout.write(require.resolve('@react-native-loom/motion/package.json', {paths: [process.argv[1]]}))" "${RN_GPUI_PROJECT_ROOT}"
    RESULT_VARIABLE _loom_motion_result
    OUTPUT_VARIABLE _loom_motion_package_json
    OUTPUT_STRIP_TRAILING_WHITESPACE)
  if(NOT _loom_motion_result EQUAL 0 OR NOT EXISTS "${_loom_motion_package_json}")
    message(FATAL_ERROR "@react-native-loom/motion could not be resolved from ${RN_GPUI_PROJECT_ROOT}")
  endif()
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_loom_motion_package_json}")
  get_filename_component(_loom_motion_root "${_loom_motion_package_json}" DIRECTORY)
  set(_loom_motion_common "${_loom_motion_root}/src/ReactCommon")
  file(GLOB_RECURSE _loom_motion_upstream CONFIGURE_DEPENDS "${_loom_motion_common}/*.cpp")
  list(FILTER _loom_motion_upstream EXCLUDE REGEX "/tests/")
  list(APPEND _loom_motion_sources ${_loom_motion_upstream})
  set_property(GLOBAL APPEND PROPERTY RN_GPUI_PACKAGE_MODULE_INCLUDE_DIRS "${_loom_motion_common}")
endif()
set_property(GLOBAL APPEND PROPERTY RN_GPUI_PACKAGE_MODULE_SOURCES ${_loom_motion_sources})
set_property(GLOBAL APPEND PROPERTY RN_GPUI_PACKAGE_MODULE_INSTALLERS loom_motion)
