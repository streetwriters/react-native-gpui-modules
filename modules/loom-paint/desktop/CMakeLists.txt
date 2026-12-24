set(_loom_paint_sources "${CMAKE_CURRENT_LIST_DIR}/cpp/LoomPaintDesktop.cpp")
# A Fabric build has no paint: the entry points are there and do nothing.
if(LOOM_RENDERER)
  if(NOT RN_GPUI_PROJECT_ROOT)
    message(FATAL_ERROR
      "@react-native-gpui/loom-paint was added by the platform; RN_GPUI_PROJECT_ROOT must be set by its build.rs")
  endif()
  find_program(_gpui_node node REQUIRED)
  execute_process(
    COMMAND "${_gpui_node}" -e "process.stdout.write(require.resolve('@react-native-loom/paint/package.json', {paths: [process.argv[1]]}))" "${RN_GPUI_PROJECT_ROOT}"
    RESULT_VARIABLE _loom_paint_result
    OUTPUT_VARIABLE _loom_paint_package_json
    OUTPUT_STRIP_TRAILING_WHITESPACE)
  if(NOT _loom_paint_result EQUAL 0 OR NOT EXISTS "${_loom_paint_package_json}")
    message(FATAL_ERROR "@react-native-loom/paint could not be resolved from ${RN_GPUI_PROJECT_ROOT}")
  endif()
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_loom_paint_package_json}")
  get_filename_component(_loom_paint_root "${_loom_paint_package_json}" DIRECTORY)
  set(_loom_paint_common "${_loom_paint_root}/src/ReactCommon")
  file(GLOB_RECURSE _loom_paint_upstream CONFIGURE_DEPENDS "${_loom_paint_common}/*.cpp")
  list(FILTER _loom_paint_upstream EXCLUDE REGEX "/tests/")
  list(APPEND _loom_paint_sources ${_loom_paint_upstream})
  set_property(GLOBAL APPEND PROPERTY RN_GPUI_PACKAGE_MODULE_INCLUDE_DIRS "${_loom_paint_common}")
endif()
set_property(GLOBAL APPEND PROPERTY RN_GPUI_PACKAGE_MODULE_SOURCES ${_loom_paint_sources})
set_property(GLOBAL APPEND PROPERTY RN_GPUI_PACKAGE_MODULE_INSTALLERS loom_paint)
