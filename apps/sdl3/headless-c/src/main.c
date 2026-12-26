#include "gb/gb.h"

int main() {
  struct GameBoy* gb = gameboy_new(true);

  gameboy_destroy(gb);

  return 0;
}
