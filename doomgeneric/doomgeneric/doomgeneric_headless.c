// Headless platform for doomgeneric: no window, no input, virtual clock.
//
// Time only advances when the game sleeps, so runs are deterministic and as
// fast as the CPU allows. Used to build the oracle.
//
// Environment:
//   DG_TICS  stop after this many game tics (default 350 = 10 s of game time)
//   DG_TRACE write one line per rendered frame to this file:
//            "<gametic> <frame hash> <game-state hash>"
//   DG_EVENTS write map changes, damage, kills and death to this file
//   DG_POS   write "tic x y angle health kills items secrets" per frame (authoring aid)
//   DG_DUMP  write the last frame to this file as a PPM image
//   DG_NORENDER  do not render at all (D_Display returns at once, no frame hash: column 2 of DG_TRACE is 0).
//            Gameplay is identical (DG_POS matches a normal run tic by tic) but the state hash is NOT comparable,
//            because the screen melt and other drawing consume M_Random. ~100x faster; for authoring and bots.
//   DG_WARP  start on this map at once (Doom II map number, medium skill), as -warp <map> -skill 3 does: pistol, 50 bullets
//   DG_START_HEALTH  health of the player at that start
//   DG_INPUT input script: lines of "<tic> <down|up> <key>", '#' starts a
//            comment. Events must be sorted by tic. An event is delivered
//            before the ticcmd for <tic> (D_GetMakeTic) is built.
//            <key> is a name (up, down, left, right, fire, use, strafel, strafer, enter, escape, tab, space,
//            backspace, shift, ctrl, alt, f1..f12), a single character, or a
//            number (decimal or 0x..).
// On exit prints "tics=<n> frames=<n> hash=<fnv1a of last frame>".

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "doomgeneric.h"
#include "doomkeys.h"
#include "doomstat.h"

extern int gametic;
int D_GetMakeTic(void);
uint64_t Oracle_StateHash(void);
void Oracle_LogEvents(FILE *f);
void Oracle_LogPos(FILE *f);

static uint32_t s_now_ms = 1000;
static unsigned long s_frames = 0;

void DG_Init() {}

// FNV-1a over whole pixels (not bytes): 4x fewer multiplies, it runs per frame.
static uint64_t hash_screen(void)
{
    uint64_t h = 1469598103934665603ULL;
    for (int i = 0; i < DOOMGENERIC_RESX * DOOMGENERIC_RESY; i++) {
        h ^= (uint64_t)DG_ScreenBuffer[i];
        h *= 1099511628211ULL;
    }
    return h;
}

static FILE *s_trace = NULL;
static FILE *s_events = NULL;
static FILE *s_pos = NULL;

extern int dg_norender;

static void log_frame(uint64_t frame_hash)
{
    if (s_events)
        Oracle_LogEvents(s_events);
    if (s_pos)
        Oracle_LogPos(s_pos);
    if (s_trace)
        fprintf(s_trace, "%d %016llx %016llx\n", gametic,
                (unsigned long long)frame_hash,
                (unsigned long long)Oracle_StateHash());
}

// Called by D_Display instead of drawing when DG_NORENDER is set.
void DG_NoRenderFrame(void)
{
    s_frames++;
    log_frame(0);
}

void DG_DrawFrame()
{
    s_frames++;
    log_frame(hash_screen());
}

void DG_SleepMs(uint32_t ms) { s_now_ms += ms; }

uint32_t DG_GetTicksMs() { return s_now_ms; }

static FILE *s_script = NULL;
static int s_have_pending = 0;
static long s_pending_tic;
static int s_pending_pressed;
static unsigned char s_pending_key;

static int parse_key(const char *name)
{
    static const struct { const char *name; int key; } names[] = {
        {"up", KEY_UPARROW}, {"down", KEY_DOWNARROW},
        {"left", KEY_LEFTARROW}, {"right", KEY_RIGHTARROW},
        {"fire", KEY_FIRE}, {"use", KEY_USE},
        {"strafel", KEY_STRAFE_L}, {"strafer", KEY_STRAFE_R},
        {"enter", KEY_ENTER}, {"escape", KEY_ESCAPE}, {"tab", KEY_TAB},
        {"space", ' '}, {"backspace", KEY_BACKSPACE},
        {"shift", KEY_RSHIFT}, {"ctrl", KEY_RCTRL}, {"alt", KEY_RALT},
        {"f1", KEY_F1}, {"f2", KEY_F2}, {"f3", KEY_F3}, {"f4", KEY_F4},
        {"f5", KEY_F5}, {"f6", KEY_F6}, {"f7", KEY_F7}, {"f8", KEY_F8},
        {"f9", KEY_F9}, {"f10", KEY_F10}, {"f11", KEY_F11}, {"f12", KEY_F12},
    };
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); i++)
        if (strcmp(name, names[i].name) == 0)
            return names[i].key;
    if (name[0] && !name[1])
        return (unsigned char)name[0];
    char *end;
    long v = strtol(name, &end, 0);
    if (*end == 0 && v >= 0 && v < 256)
        return (int)v;
    return -1;
}

// Load the next event from the script into the pending slot.
static void load_pending(void)
{
    char line[256];
    s_have_pending = 0;
    while (s_script && fgets(line, sizeof(line), s_script)) {
        char *hash = strchr(line, '#');
        if (hash)
            *hash = 0;
        long tic;
        char dir[16], key[64];
        int n = sscanf(line, "%ld %15s %63s", &tic, dir, key);
        if (n == 0 || n == EOF)
            continue;
        int k = n == 3 ? parse_key(key) : -1;
        if (k < 0 || (strcmp(dir, "down") && strcmp(dir, "up"))) {
            fprintf(stderr, "DG_INPUT: bad line: %s\n", line);
            exit(1);
        }
        s_pending_tic = tic;
        s_pending_pressed = strcmp(dir, "down") == 0;
        s_pending_key = (unsigned char)k;
        s_have_pending = 1;
        return;
    }
}

#ifdef DG_BOT
int Bot_GetKey(long now_tic, int *pressed, unsigned char *key);
int Bot_Finished(long tic);
void Bot_Summary(void);
#endif

int DG_GetKey(int *pressed, unsigned char *key)
{
    long now_tic = D_GetMakeTic();
#ifdef DG_BOT
    { int p; int r = Bot_GetKey(now_tic, &p, key); *pressed = p; return r; }
#endif
    if (!s_have_pending || s_pending_tic > now_tic)
        return 0;
    *pressed = s_pending_pressed;
    *key = s_pending_key;
    load_pending();
    return 1;
}

void DG_SetWindowTitle(const char *title) { (void)title; }


static void dump_screen(const char *path)
{
#ifdef CMAP256
    fprintf(stderr, "DG_DUMP is not supported with CMAP256\n");
#else
    FILE *f = fopen(path, "wb");
    if (!f) {
        perror(path);
        exit(1);
    }
    fprintf(f, "P6\n%d %d\n255\n", DOOMGENERIC_RESX, DOOMGENERIC_RESY);
    for (int i = 0; i < DOOMGENERIC_RESX * DOOMGENERIC_RESY; i++) {
        pixel_t p = DG_ScreenBuffer[i];
        fputc((p >> 16) & 0xff, f);
        fputc((p >> 8) & 0xff, f);
        fputc(p & 0xff, f);
    }
    fclose(f);
#endif
}

int main(int argc, char **argv)
{
    const char *env = getenv("DG_TICS");
    int max_tics = env ? atoi(env) : 350;

    const char *script = getenv("DG_INPUT");
    if (script) {
        s_script = fopen(script, "r");
        if (!s_script) {
            perror(script);
            return 1;
        }
        load_pending();
    }

    const char *trace = getenv("DG_TRACE");
    if (trace) {
        s_trace = fopen(trace, "w");
        if (!s_trace) {
            perror(trace);
            return 1;
        }
    }

    const char *events = getenv("DG_EVENTS");
    if (events) {
        s_events = fopen(events, "w");
        if (!s_events) {
            perror(events);
            return 1;
        }
    }

    const char *pos = getenv("DG_POS");
    if (pos && !(s_pos = fopen(pos, "w"))) {
        perror(pos);
        return 1;
    }

    dg_norender = getenv("DG_NORENDER") != NULL;
    char *args[argc + 5];
    char *warp = getenv("DG_WARP");
    if (warp) {
        memcpy(args, argv, argc * sizeof *args);
        args[argc] = "-warp"; args[argc + 1] = warp; args[argc + 2] = "-skill"; args[argc + 3] = "3"; args[argc + 4] = NULL;
        argv = args;
        argc += 4;
    }
    doomgeneric_Create(argc, argv);
    const char *health = getenv("DG_START_HEALTH");
    if (warp && health) {
        player_t *p = &players[consoleplayer];
        if (gamestate != GS_LEVEL || !p->mo) {
            fprintf(stderr, "DG_START_HEALTH: no player yet\n");
            return 1;
        }
        p->health = p->mo->health = atoi(health);
    }
    while (gametic < max_tics) {
        doomgeneric_Tick();
#ifdef DG_BOT
        if (Bot_Finished(gametic)) break;
#endif
    }
#ifdef DG_BOT
    Bot_Summary();
#endif

    if (s_trace)
        fclose(s_trace);
    if (s_events)
        fclose(s_events);
    if (s_pos)
        fclose(s_pos);

    const char *dump = getenv("DG_DUMP");
    if (dump)
        dump_screen(dump);

    printf("tics=%d frames=%lu hash=%016llx\n", gametic, s_frames,
           (unsigned long long)hash_screen());
    return 0;
}
