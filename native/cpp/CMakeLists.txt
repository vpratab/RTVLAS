cmake_minimum_required(VERSION 3.22)
project(rtvlas_native_demo LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

set(RTVLAS_NATIVE_DIR ${CMAKE_CURRENT_LIST_DIR}/..)
set(RTVLAS_RUST_LIB ${RTVLAS_NATIVE_DIR}/target/release/librtvlas_native.a)
set(RTVLAS_CARGO "$ENV{HOME}/.cargo/bin/cargo")

add_custom_target(rtvlas_rust ALL
  COMMAND ${RTVLAS_CARGO} build --manifest-path "${RTVLAS_NATIVE_DIR}/Cargo.toml" --release
  WORKING_DIRECTORY ${RTVLAS_NATIVE_DIR}
  COMMENT "Building Rust core"
)

add_executable(rtvlas_native_demo src/demo.cpp)
add_dependencies(rtvlas_native_demo rtvlas_rust)
target_include_directories(rtvlas_native_demo PRIVATE ${RTVLAS_NATIVE_DIR}/include)
target_link_libraries(rtvlas_native_demo PRIVATE ${RTVLAS_RUST_LIB})

add_executable(rtvlas_validator src/telemetry_harness.cpp)
add_dependencies(rtvlas_validator rtvlas_rust)
target_include_directories(rtvlas_validator PRIVATE ${RTVLAS_NATIVE_DIR}/include)
target_link_libraries(rtvlas_validator PRIVATE ${RTVLAS_RUST_LIB})
