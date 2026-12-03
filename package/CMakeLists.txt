# NitroUI's Android build adds an app's layout engine with add_subdirectory and links the
# NitroLayoutProvider target it defines. This one is the Rust library, built for each Android ABI by
# scripts/build-android.sh, with NitroLayout, whose common code the provider's functions sit beside.
cmake_minimum_required(VERSION 3.22.1)
project(NitroLayoutTaffy LANGUAGES C)

set(NITRO_UI_TAFFY_LIBRARY "${CMAKE_CURRENT_SOURCE_DIR}/android/${ANDROID_ABI}/libnitro_ui_taffy_layout.a")
if(NOT EXISTS "${NITRO_UI_TAFFY_LIBRARY}")
  message(FATAL_ERROR "nitro-ui-taffy-layout has no library for ${ANDROID_ABI}: NitroUI builds arm64-v8a and x86_64.")
endif()

add_library(NitroUITaffyLayout STATIC IMPORTED)
set_target_properties(NitroUITaffyLayout PROPERTIES IMPORTED_LOCATION "${NITRO_UI_TAFFY_LIBRARY}")

add_library(NitroLayoutTaffy INTERFACE)
# What Rust's standard library links on Android, as `rustc --print native-static-libs` lists it.
target_link_libraries(NitroLayoutTaffy INTERFACE NitroLayout NitroUITaffyLayout dl log m)
add_library(NitroLayoutProvider ALIAS NitroLayoutTaffy)
