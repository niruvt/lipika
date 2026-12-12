cmake_minimum_required(VERSION 3.22.1)
project(chakra_bridge C)

if(ANDROID_ABI STREQUAL "arm64-v8a")
  set(RUST_TRIPLE aarch64-linux-android)
elseif(ANDROID_ABI STREQUAL "armeabi-v7a")
  set(RUST_TRIPLE armv7-linux-androideabi)
elseif(ANDROID_ABI STREQUAL "x86_64")
  set(RUST_TRIPLE x86_64-linux-android)
else()
  message(FATAL_ERROR "Unsupported ABI ${ANDROID_ABI}")
endif()

add_library(swarachakra_ffi STATIC IMPORTED)
set_target_properties(swarachakra_ffi PROPERTIES
  IMPORTED_LOCATION ${RUST_TARGET_DIR}/${RUST_TRIPLE}/release/libswarachakra_ffi.a)

add_library(chakra_bridge SHARED bridge.c)
target_include_directories(chakra_bridge PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/../../../../../ffi/include)
target_link_libraries(chakra_bridge swarachakra_ffi log m dl)
