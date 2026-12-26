#pragma once

#ifdef __cplusplus
#include <cstddef>
#include <cstdint>

constexpr auto SCREEN_WIDTH = std::size_t{160};
constexpr auto SCREEN_HEIGHT = std::size_t{144};
constexpr auto FRAMEBUFFER_BYTES_SIZE = std::size_t{(SCREEN_WIDTH * SCREEN_HEIGHT) * sizeof(std::uint32_t)};
#else
#if defined(_MSC_VER) && !defined(__llvm__) && !defined(__INTEL_COMPILER)
#error "MSVC's C23 support is poor, please just use clang-cl or anything else instead."
#endif

#include <stdbool.h> // while AppleClang doesn't support it :(
#include <stddef.h>
#include <stdint.h>

static const size_t SCREEN_WIDTH = 160;
static const size_t SCREEN_HEIGHT = 144;
static const size_t FRAMEBUFFER_BYTES_SIZE = (SCREEN_WIDTH * SCREEN_HEIGHT) * sizeof(uint32_t);
#endif

#ifdef __cplusplus
extern "C" {
#endif
enum Button: uint8_t {
  A = 0,
  B = 1,
  SELECT = 2,
  START = 3,
  RIGHT = 4,
  LEFT = 5,
  UP = 6,
  DOWN = 7,
};

struct GameBoy;

struct Buffer {
  const uint8_t* data;
  size_t size;
};

struct GameBoy* gameboy_new(bool is_cgb);
void gameboy_destroy(struct GameBoy* gb_ptr);
void gameboy_reset(struct GameBoy* gb_ptr);
bool gameboy_load(struct GameBoy* gb_ptr, struct Buffer bootrom, struct Buffer rom);
void gameboy_run_frame(struct GameBoy* gb_ptr);
void gameboy_set_joypad_button(struct GameBoy* gb_ptr, enum Button button, bool value);
void gameboy_joypad_button_up(struct GameBoy* gb_ptr, enum Button button);
void gameboy_joypad_button_down(struct GameBoy* gb_ptr, enum Button button);
void gameboy_draw_into_frame_rgba8888(struct GameBoy* gb_ptr, uint8_t* frame);
void gameboy_add_audio_callback(struct GameBoy* gb_ptr, void* userdata, void (*callback)(void*, const float*, size_t));
#ifdef __cplusplus
}
#endif
