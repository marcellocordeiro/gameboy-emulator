# All this does is test C23 conformance

set(SOURCES
  src/main.c
)

add_executable(gameboy-emulator-headless-c ${SOURCES})

set_project_options(gameboy-emulator-headless-c)
set_compiler_warnings(gameboy-emulator-headless-c)

target_link_libraries(
  gameboy-emulator-headless-c
  PRIVATE
    gb::core
)

  set_target_properties(
    gameboy-emulator-headless-c
    PROPERTIES
      C_STANDARD 23
      C_STANDARD_REQUIRED YES
      C_EXTENSIONS NO
  )
