// Headless platform for doomgeneric: no window, no input, virtual clock.
//
// Time only advances when the game sleeps, so runs are deterministic and as
// fast as the CPU allows. Used to build the oracle.
//
// Environment:
//   DG_TICS  stop after this many game tics (default 350 = 10 s of game time)
// On exit prints "tics=<n> frames=<n> hash=<fnv1a of last frame>".

#include <stdio.h>
#include <stdlib.h>

#include "doomgeneric.h"

extern int gametic;

static uint32_t s_now_ms = 1000;
static unsigned long s_frames = 0;

void DG_Init() {}

void DG_DrawFrame() { s_frames++; }

void DG_SleepMs(uint32_t ms) { s_now_ms += ms; }

uint32_t DG_GetTicksMs() { return s_now_ms; }

int DG_GetKey(int *pressed, unsigned char *key)
{
    (void)pressed;
    (void)key;
    return 0;
}

void DG_SetWindowTitle(const char *title) { (void)title; }

static uint64_t hash_screen(void)
{
    uint64_t h = 1469598103934665603ULL;
    for (int i = 0; i < DOOMGENERIC_RESX * DOOMGENERIC_RESY; i++) {
        pixel_t p = DG_ScreenBuffer[i];
        for (size_t b = 0; b < sizeof(p); b++) {
            h ^= (p >> (8 * b)) & 0xff;
            h *= 1099511628211ULL;
        }
    }
    return h;
}

int main(int argc, char **argv)
{
    const char *env = getenv("DG_TICS");
    int max_tics = env ? atoi(env) : 350;

    doomgeneric_Create(argc, argv);
    while (gametic < max_tics)
        doomgeneric_Tick();

    printf("tics=%d frames=%lu hash=%016llx\n", gametic, s_frames,
           (unsigned long long)hash_screen());
    return 0;
}
