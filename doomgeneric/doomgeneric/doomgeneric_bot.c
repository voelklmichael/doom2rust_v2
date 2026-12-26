// Autopilot used to *generate* oracle input scripts (never part of the game).
//
// Linked into doomgeneric_bot (Makefile.bot) instead of a script reader: each
// tic it looks at the live game state, decides which keys to hold and returns
// the key events. Every event is also written to $DG_BOTOUT in the oracle
// input-script format, so the run can be replayed by the normal headless
// binary (the replay must give the same trace: that is what the oracle checks).
//
// The bot: new game E1M1 -> iddqd -> idclev <map> -> grid pathfinding over the
// real sector geometry to touch every pickup, press switches / doors when
// something is unreachable, then leave through the normal exit.
//
// Environment: DG_BOT_MAP=<ep><map> e.g. 11, 12 ... DG_BOTOUT, DG_BOTLOG (position trace)
#include <fcntl.h>
#include <strings.h>
#include <sys/wait.h>
#include <unistd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <stdint.h>

#include "doomdef.h"
#include "doomkeys.h"
#include "doomstat.h"
#include "d_player.h"
#include "info.h"
#include "p_local.h"
#include "p_mobj.h"
#include "p_spec.h"
#include "r_state.h"
#include "r_main.h"
#include "m_fixed.h"

extern thinker_t thinkercap;
extern int leveltime;

// ---------------------------------------------------------------- key output
typedef struct { long tic; int pressed; int key; } ev_t;
static ev_t q[4096]; static int qh, qt;
static FILE *outf, *botlog;
static int held[256];

static const char *key_name(int k)
{
    static char b[8];
    switch (k) {
    case KEY_UPARROW: return "up"; case KEY_DOWNARROW: return "down";
    case KEY_LEFTARROW: return "left"; case KEY_RIGHTARROW: return "right";
    case KEY_FIRE: return "fire"; case KEY_USE: return "use";
    case KEY_ENTER: return "enter"; case KEY_RSHIFT: return "shift";
    case KEY_STRAFE_L: return "strafel"; case KEY_STRAFE_R: return "strafer";
    }
    if (k >= '0' && k <= 'z') { b[0] = k; b[1] = 0; return b; }
    snprintf(b, sizeof b, "%d", k); return b;
}

static int sh_a, sh_n, forked; static char sh_w1, sh_w2;
static int shooting;      // DG_BOT_SHOOT: keep firing, whatever the controller wants
static void emit(long tic, int pressed, int key)
{
    if (key == KEY_FIRE && shooting) pressed = 1;
    if (held[key] == pressed) return;
    held[key] = pressed;
    q[qt++ & 4095] = (ev_t){tic, pressed, key};
    if (outf) fprintf(outf, "%ld %s %s\n", tic, pressed ? "down" : "up", key_name(key));
}

// scripted (future) events: menu, cheat typing
static ev_t sched[256]; static int ns, si;
static void sched_key(long tic, int key, int dur)
{
    sched[ns++] = (ev_t){tic, 1, key};
    sched[ns++] = (ev_t){tic + dur, 0, key};
}

// ---------------------------------------------------------------- level data
#define CS 8
static int gx0, gy0, gw, gh;            // grid origin (map units) and size
static unsigned char *blk, *nearw, *okc, *doorc, *softc, *solidc;
static short *flr;
static int *secg;                       // sector index at lattice points (spacing CS)
static int sgw;
static int *dist; static int *par;
static int map_id = -1;
static int dfront[512][4], dfkey[512][4], dfn[512];       // sectors a door is opened from and the key needed on that side (-1 none)
static int have_key(int k);
static int side_open(int door, int from) { for (int q = 0; q < dfn[door]; q++) if (dfront[door][q] == from && (dfkey[door][q] < 0 || have_key(dfkey[door][q]))) return 1; return 0; }
static int *csecs; static short *samp; static unsigned char *ledge;
static int *door_key;                   // per sector: -1 none, else key colour 0..2, 9 = keyless
static short *cmin, *cfl; static int cur_lift_sec = -1, cur_lift_floor;
static int *open_ceil; static unsigned char *remote_s, *lift_s; static int *lift_low; static unsigned char *lift_self;

#define FI(x) ((x) >> 16)
#define IDX(cx, cy) ((cy) * gw + (cx))

static int manual_door(int s) { return s == 1 || (s >= 26 && s <= 28) || s == 31 || s == 32 || s == 33 || s == 34 || s == 117 || s == 118; }
static int key_of(int s)
{
    switch (s) {
    case 26: case 32: case 99: case 133: return 0;
    case 27: case 34: case 136: case 137: return 1;
    case 28: case 33: case 134: case 135: return 2;
    }
    return -1;
}
static int remote_door(int s)
{
    static const int r[] = {2,3,4,16,29,42,46,50,61,63,75,76,86,90,99,103,105,106,107,108,109,110,111,112,113,114,115,116,133,134,135,136,137};
    for (unsigned i = 0; i < sizeof r / sizeof *r; i++) if (r[i] == s) return 1;
    return 0;
}
static int fast_mode(void);
// a switch line on the door it opens (tag of its own back sector): works like a manual door
static int own_door(const line_t *l)
{
    int s = l->special;
    return (s == 29 || s == 61 || s == 63 || s == 103 || s == 111 || s == 112 || s == 114 || s == 115) && l->tag && l->backsector && l->backsector->tag == l->tag;
}
static int brain_hp(void) { for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) if (t->function.acp1 == (actionf_p1)P_MobjThinker && ((mobj_t *)t)->type == MT_BOSSBRAIN) return ((mobj_t *)t)->health; return -1; }      // health of the Boss Brain (MAP30), only for the log
static int is_d2(void) { return gamemode == commercial; }
static int lift_spec(int s) { return s == 10 || s == 21 || s == 62 || s == 88 || s == 120 || s == 121 || s == 122 || s == 123; }
// DG_BOT_SECRET=1: leave through the secret exit
static int secret_exit(void) { static int f = -1; if (f < 0) f = getenv("DG_BOT_SECRET") != NULL; return f; }
static int exit_normal(int s) { return secret_exit() ? s == 51 || s == 124 : s == 11 || s == 52; }
static int exit_secret(int s) { return secret_exit() ? s == 11 || s == 52 : s == 51 || s == 124; }
static int use_spec(int s)  // switch-type specials (S1/SR), excluding exits and doors
{
    if (s == 42 || s == 50) { static int nc = -1; if (nc < 0) nc = getenv("DG_BOT_NOCHEAT") != NULL; if (nc) return 0; }      // closes a door: nothing to win
    static const int r[] = {46,24,47,7,9,14,15,18,20,21,23,29,33,41,42,43,45,49,50,55,60,61,62,63,64,66,67,68,69,70,71,78,99,101,102,103,111,112,113,114,115,116,118,122,123,127,131,132,133,134,135,136,137,138,139,140};
    for (unsigned i = 0; i < sizeof r / sizeof *r; i++) if (r[i] == s) return 1;
    return 0;
}

static void seg_dist_mark(unsigned char *m, line_t *l, double rad)
{
    double ax = FI(l->v1->x), ay = FI(l->v1->y), bx = FI(l->v2->x), by = FI(l->v2->y);
    int c0 = (int)floor((fmin(ax, bx) - rad - gx0) / CS), c1 = (int)ceil((fmax(ax, bx) + rad - gx0) / CS);
    int r0 = (int)floor((fmin(ay, by) - rad - gy0) / CS), r1 = (int)ceil((fmax(ay, by) + rad - gy0) / CS);
    if (c0 < 0) c0 = 0; if (r0 < 0) r0 = 0; if (c1 >= gw) c1 = gw - 1; if (r1 >= gh) r1 = gh - 1;
    double dx = bx - ax, dy = by - ay, L2 = dx * dx + dy * dy;
    for (int cy = r0; cy <= r1; cy++)
        for (int cx = c0; cx <= c1; cx++) {
            double px = gx0 + cx * CS, py = gy0 + cy * CS;
            double t = L2 > 0 ? ((px - ax) * dx + (py - ay) * dy) / L2 : 0;
            if (t < 0) t = 0; if (t > 1) t = 1;
            double ex = ax + t * dx - px, ey = ay + t * dy - py;
            if (ex * ex + ey * ey < rad * rad) m[IDX(cx, cy)] = 1;
        }
}

static sector_t *sector_at(int x, int y) { return R_PointInSubsector(x << 16, y << 16)->sector; }

static void level_init(void)
{
    free(blk); free(nearw); free(okc); free(doorc); free(softc); free(solidc); free(flr); free(secg); free(dist); free(par);
    free(door_key); free(csecs); free(open_ceil); free(remote_s); free(lift_s);
    int minx = 1 << 30, miny = 1 << 30, maxx = -(1 << 30), maxy = -(1 << 30);
    for (int i = 0; i < numvertexes; i++) {
        int x = FI(vertexes[i].x), y = FI(vertexes[i].y);
        if (x < minx) minx = x; if (x > maxx) maxx = x; if (y < miny) miny = y; if (y > maxy) maxy = y;
    }
    gx0 = minx - 32; gy0 = miny - 32;
    gw = (maxx - minx + 64) / CS + 2; gh = (maxy - miny + 64) / CS + 2;
    size_t n = (size_t)gw * gh;
    blk = calloc(n, 1); nearw = calloc(n, 1); okc = calloc(n, 1); doorc = calloc(n, 1); softc = calloc(n, 1); solidc = calloc(n, 1);
    flr = calloc(n, sizeof(short)); dist = malloc(n * sizeof(int)); par = malloc(n * sizeof(int));
    sgw = gw + 8; secg = malloc((size_t)sgw * (gh + 8) * sizeof(int));
    for (int cy = -4; cy < gh + 4; cy++)
        for (int cx = -4; cx < gw + 4; cx++) {
            sector_t *s = sector_at(gx0 + cx * CS, gy0 + cy * CS);
            secg[(cy + 4) * sgw + cx + 4] = s - sectors;
        }
    free(samp); samp = malloc(n * 5 * sizeof(short)); free(cmin); cmin = calloc(n, sizeof(short)); free(cfl); cfl = calloc(n, sizeof(short));
    for (int cy = 0; cy < gh; cy++) for (int cx = 0; cx < gw; cx++) {
        static const int ox[5] = {0, -15, 15, -15, 15}, oy[5] = {0, -15, -15, 15, 15};
        for (int k = 0; k < 5; k++) samp[IDX(cx, cy) * 5 + k] = (short)(sector_at(gx0 + cx * CS + ox[k], gy0 + cy * CS + oy[k]) - sectors);
    }
    csecs = malloc(n * sizeof(int));
    for (int cy = 0; cy < gh; cy++) for (int cx = 0; cx < gw; cx++) csecs[IDX(cx, cy)] = secg[(cy + 4) * sgw + cx + 4];
    memset(dfn, 0, sizeof dfn);
    free(ledge); ledge = calloc(n, 1);
    { unsigned char *e = calloc(n, 1), *t = calloc(n, 1);
      for (int cy = 1; cy < gh - 1; cy++) for (int cx = 1; cx < gw - 1; cx++) {
          int c = IDX(cx, cy), fc = FI(sectors[csecs[c]].floorheight);
          static const int d4[4][2] = {{1,0},{-1,0},{0,1},{0,-1}};
          for (int k = 0; k < 4; k++) if (FI(sectors[csecs[IDX(cx + d4[k][0], cy + d4[k][1])]].floorheight) <= fc - 25) e[c] = 1;
      }
      for (int cy = 0; cy < gh; cy++) for (int cx = 0; cx < gw; cx++) if (e[IDX(cx, cy)])
          for (int dx = -5; dx <= 5; dx++) { int x = cx + dx; if (x >= 0 && x < gw) t[IDX(x, cy)] = 1; }
      for (int cy = 0; cy < gh; cy++) for (int cx = 0; cx < gw; cx++) if (t[IDX(cx, cy)])
          for (int dy = -5; dy <= 5; dy++) { int y = cy + dy; if (y >= 0 && y < gh) ledge[IDX(cx, y)] = 1; }
      free(e); free(t); }
    door_key = malloc(numsectors * sizeof(int)); open_ceil = calloc(numsectors, sizeof(int));
    remote_s = calloc(numsectors, 1); lift_s = calloc(numsectors, 1);
    for (int i = 0; i < numsectors; i++) door_key[i] = -1;
    for (int i = 0; i < numlines; i++) {
        line_t *l = &lines[i];
        if (!(l->flags & ML_TWOSIDED) || l->sidenum[1] == -1) {
            seg_dist_mark(blk, l, 16.5); seg_dist_mark(nearw, l, 26);
        } else if (l->flags & ML_BLOCKING) {
            seg_dist_mark(blk, l, 16.5); seg_dist_mark(nearw, l, 26);
        } else {
            seg_dist_mark(nearw, l, 20);
        }
        if ((manual_door(l->special) || (fast_mode() && own_door(l))) && l->backsector) {
            int k = key_of(l->special);
            { int *dk = &door_key[l->backsector - sectors]; *dk = k < 0 || *dk == 9 ? 9 : k; }      // a side without a key counts for the door, side_open() knows the sides
            { int ds = l->backsector - sectors, fs = l->frontsector - sectors; if (ds < 512 && dfn[ds] < 4) { dfkey[ds][dfn[ds]] = k; dfront[ds][dfn[ds]++] = fs; } }
        }
        if (l->special && l->tag) {
            for (int s = 0; s < numsectors; s++) if (sectors[s].tag == l->tag) {
                if (remote_door(l->special)) remote_s[s] = 1;
                if (lift_spec(l->special)) lift_s[s] = 1;
            }
        }
    }
    free(lift_low); lift_low = calloc(numsectors, sizeof(int));
    free(lift_self); lift_self = calloc(numsectors, 1);
    for (int i = 0; i < numlines; i++) {
        line_t *l = &lines[i];
        if ((l->special != 88 && !(is_d2() && l->special == 120)) || !l->tag) continue;      // WR lift: crossing a border line of the lift pad lowers it
        for (int s = 0; s < numsectors; s++)
            if (lift_s[s] && sectors[s].tag == l->tag && (l->frontsector == &sectors[s] || l->backsector == &sectors[s])) lift_self[s] = 1;
    }
    for (int s = 0; s < numsectors; s++) {
        if (!lift_s[s]) continue;
        int low = 32767 << 16;
        for (int j = 0; j < sectors[s].linecount; j++) {
            line_t *l = sectors[s].lines[j];
            sector_t *o = l->frontsector == &sectors[s] ? l->backsector : l->frontsector;
            if (o && o->floorheight < low) low = o->floorheight;
        }
        lift_low[s] = low < sectors[s].floorheight ? low : sectors[s].floorheight;
    }
    for (int s = 0; s < numsectors; s++) {
        if (door_key[s] < 0) continue;
        int low = 32767 << 16;
        for (int j = 0; j < sectors[s].linecount; j++) {
            line_t *l = sectors[s].lines[j];
            sector_t *o = l->frontsector == &sectors[s] ? l->backsector : l->frontsector;
            if (o && o->ceilingheight < low) low = o->ceilingheight;
        }
        open_ceil[s] = low - (4 << 16);
    }
}

static int have_key(int c) { player_t *p = &players[consoleplayer]; return p->cards[c] || p->cards[c + 3]; }

static int fast_mode(void);
static unsigned char *telec; static int tele_open;   // telec: cell near a teleporter line
typedef struct { int line, dest, end_room; double ax, ay, bx, by; } tele_t;
static long cur_tic;
static tele_t teles[256]; static int nteles;
static int cell_of(int x, int y);
static int end_health, end_armor, end_ammo[NUMAMMO], end_weapons, end_kills, end_tkills, end_items, end_titems, end_secrets;
static int nocheat(void);
static long all_done_tic;      // when the last monster and the last counted item of this level were done
// a crusher start line whose floor is still to be raised by an unused one-time switch: a crusher blocks that switch for good
static int crush_locked(int line)
{
    if (!nocheat() || !lines[line].tag || !lines[line].special) return 0;
    for (int i = 0; i < numlines; i++) { int sp = lines[i].special; if (lines[i].tag == lines[line].tag && (sp == 18 || sp == 20 || sp == 14 || sp == 15 || sp == 101 || sp == 102 || sp == 23 || sp == 71 || sp == 55)) return 1; }
    return 0;
}
static short sp_step[64];     // tics spent on the way to each manoeuvre, fights not counted
static int crush_locks(void) { for (int i = 0; i < nteles; i++) if (teles[i].dest == -3 && crush_locked(teles[i].line)) return 1; return 0; }
static void init_tele(void)
{
    telec = calloc((size_t)gw * gh, 1); nteles = 0;
    for (int i = 0; i < numlines && nteles < 256; i++) {
        int ex = lines[i].special == 52 || lines[i].special == 124;    // walk-over exits: a wall until everything is done
        int cr = lines[i].special == 73 || lines[i].special == 77 || lines[i].special == 25 || lines[i].special == 6 || lines[i].special == 141;   // starts a crusher: its floor can never be moved again, so go there last
        if (!ex && !cr && ((lines[i].special != 97 && lines[i].special != 39) || !lines[i].tag)) continue;
        int dest = -1, end_room = 0;    // same search order as EV_Teleport
        for (int k = 0; k < numsectors && dest < 0 && !ex && !cr; k++) if (sectors[k].tag == lines[i].tag)
            for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {
                if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
                mobj_t *m = (mobj_t *)t; if (m->type != MT_TELEPORTMAN || m->subsector->sector != &sectors[k]) continue;
                dest = cell_of(FI(m->x), FI(m->y)); end_room = sectors[k].special == 11; break;
            }
        if (cr) dest = -3;
        if (dest < 0 && !ex && !cr) continue;
        double ax = FI(lines[i].v1->x), ay = FI(lines[i].v1->y), dx = FI(lines[i].v2->x) - ax, dy = FI(lines[i].v2->y) - ay, len = hypot(dx, dy); int n = (int)(len / 4) + 1;
        teles[nteles++] = (tele_t){i, dest, end_room, ax, ay, ax + dx, ay + dy}; int mark = ex ? 2 : cr ? (crush_locked(i) ? 12 : 4) : 1;
        for (int k = 0; k <= n; k++) {
            int cx = (int)((ax + dx * k / n - gx0) / CS), cy = (int)((ay + dy * k / n - gy0) / CS);
            for (int y = cy - 2; y <= cy + 2; y++) for (int x = cx - 2; x <= cx + 2; x++) if (x >= 0 && y >= 0 && x < gw && y < gh) telec[IDX(x, y)] |= mark;
        }
    }
}
// index of the teleporter line crossed front -> back by the segment, or -1
static int tele_cross(double x0, double y0, double x1, double y1)
{
    for (int i = 0; i < nteles; i++) {
        tele_t *t = &teles[i]; if (!lines[t->line].special) continue;
        double dx = t->bx - t->ax, dy = t->by - t->ay;
        double s0 = (x0 - t->ax) * dy - (y0 - t->ay) * dx, s1 = (x1 - t->ax) * dy - (y1 - t->ay) * dx;   // > 0: front (right) side
        if (t->dest < 0 ? (s0 >= 0) == (s1 >= 0) : !(s0 >= 0 && s1 < 0)) continue;
        double u = s0 / (s0 - s1), x = x0 + (x1 - x0) * u, y = y0 + (y1 - y0) * u, l2 = dx * dx + dy * dy, w = ((x - t->ax) * dx + (y - t->ay) * dy) / l2;
        if (w > -0.02 && w < 1.02) return i;
    }
    return -1;
}
static long tele_go = -100;     // last tic the path wanted to go through a teleporter
static int exit_ok;     // everything else is done: exit lines may be crossed
static int *tvia;       // for a cell reached through a teleporter: the cell just behind the line
static int grid_gen;
static int nocheat(void);
// crushers: planned as open, crossed only while the ceiling is high enough
static unsigned char crush_s[2048]; static int crush_done;
static int crush_top(int s)
{
    int top = 32767 << 16 >> 16; sector_t *sc = &sectors[s]; int lo = 1 << 30;
    for (int j = 0; j < sc->linecount; j++) { line_t *l = sc->lines[j]; sector_t *o = l->frontsector == sc ? l->backsector : l->frontsector; if (o && o != sc && FI(o->ceilingheight) < lo) lo = FI(o->ceilingheight); }
    (void)top; return lo > FI(sc->ceilingheight) && lo < (1 << 30) ? lo : FI(sc->ceilingheight);
}
static void find_crushers(void)
{
    crush_done = 1;
    for (int i = 0; i < numlines; i++) { int sp = lines[i].special; if (sp != 6 && sp != 25 && sp != 73 && sp != 77 && sp != 141) continue;
        for (int s = 0; s < numsectors && s < 2048; s++) if (lines[i].tag && sectors[s].tag == lines[i].tag) crush_s[s] = 1; }
}
static int crusher_moving(int s) { return s < 2048 && crush_s[s] && sectors[s].specialdata != NULL; }
static void rebuild(void)
{
    grid_gen++;
    if (!telec) init_tele();
    // static solid decorations / barrels block, live monsters are soft obstacles
    memset(solidc, 0, (size_t)gw * gh); memset(softc, 0, (size_t)gw * gh);
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {
        if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
        mobj_t *m = (mobj_t *)t;
        if (m == players[consoleplayer].mo || !(m->flags & MF_SOLID)) continue;
        int r = FI(m->radius) + 15, mx = FI(m->x), my = FI(m->y);
        unsigned char *dst = ((m->flags & MF_COUNTKILL) || (fast_mode() && m->type == MT_SKULL)) ? softc : solidc;
        if (m->type == MT_BARREL) dst = solidc;
        for (int cy = (my - r - gy0) / CS; cy <= (my + r - gy0) / CS + 1; cy++)
            for (int cx = (mx - r - gx0) / CS; cx <= (mx + r - gx0) / CS + 1; cx++)
                if (cx >= 0 && cy >= 0 && cx < gw && cy < gh) {
                    double ex = gx0 + cx * CS - mx, ey = gy0 + cy * CS - my;
                    if (fabs(ex) < r && fabs(ey) < r) dst[IDX(cx, cy)] = 1;
                }
    }
    static const int ox[5] = {0, -16, 16, -16, 16}, oy[5] = {0, -16, -16, 16, 16};
    if (nocheat() && !crush_done) find_crushers();
    int locks = fast_mode() && nteles && crush_locks();
    static int *live, nlive;    // cells inside the map (reachable from any thing without crossing a wall); the void is skipped
    if (!live) {
        size_t n = (size_t)gw * gh; unsigned char *seen = calloc(n, 1); live = malloc(n * sizeof *live);
        for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {
            if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
            int cx = (FI(((mobj_t *)t)->x) - gx0) / CS, cy = (FI(((mobj_t *)t)->y) - gy0) / CS;
            for (int y = cy - 3; y <= cy + 3; y++) for (int x = cx - 3; x <= cx + 3; x++) if (x >= 0 && y >= 0 && x < gw && y < gh && !blk[IDX(x, y)] && !seen[IDX(x, y)]) { seen[IDX(x, y)] = 1; live[nlive++] = IDX(x, y); }
        }
        for (int h = 0; h < nlive; h++) for (int dy = -1; dy <= 1; dy++) for (int dx = -1; dx <= 1; dx++) {
            int x = live[h] % gw + dx, y = live[h] / gw + dy; if (x < 0 || y < 0 || x >= gw || y >= gh) continue;
            int c = IDX(x, y); if (!blk[c] && !seen[c]) { seen[c] = 1; live[nlive++] = c; }
        }
        free(seen);
    }
    static int full_done; int nc_ = fast_mode() && full_done ? nlive : gw * gh; full_done = 1;
    for (int ci = 0; ci < nc_; ci++) {
            int c = nc_ == nlive ? live[ci] : ci;
            okc[c] = 0; doorc[c] = 0;
            int maxf = -32768 << 0, minc = 32767, isdoor = 0, bad = 0, lift = 0;
            maxf = -32768;
            for (int k = 0; k < 5; k++) {
                int s = samp[c * 5 + k];
                sector_t *sc = &sectors[s];
                int f = FI(sc->floorheight), ce = FI(sc->ceilingheight);
                if (door_key[s] >= 0 && ce - f < 56) {
                    if (door_key[s] < 3 && !have_key(door_key[s])) bad = 1;
                    isdoor = 1; ce = FI(open_ceil[s]);
                }
                if (nocheat() && crusher_moving(s)) ce = crush_top(s);
                if (lift_s[s]) { lift = 1; f = FI(lift_low[s]); }
                if (f > maxf) maxf = f;
                if (ce < minc) minc = ce;
            }
            flr[c] = (short)maxf; cmin[c] = (short)minc; cfl[c] = (short)FI(sectors[samp[c * 5]].floorheight);
            if (blk[c] || bad || minc - maxf < 56) continue;
            if (fast_mode() && !exit_ok && (telec[c] & 2)) continue;
            if (locks && (telec[c] & 8)) continue;
            okc[c] = 1; doorc[c] = isdoor | (lift << 1);
    }
}

// ---------------------------------------------------------------- Dijkstra
typedef struct { int d, c; } hn_t;
static hn_t *heap; static int hn, hcap;
static void heap_push(int d, int c)
{
    if (hn >= hcap) { hcap = hcap ? hcap * 2 : 1 << 16; heap = realloc(heap, hcap * sizeof *heap); }
    int i = hn++;
    while (i > 0 && heap[(i - 1) / 2].d > d) { heap[i] = heap[(i - 1) / 2]; i = (i - 1) / 2; }
    heap[i] = (hn_t){d, c};
}
static hn_t heap_pop(void)
{
    hn_t r = heap[0], x = heap[--hn]; int i = 0;
    for (;;) {
        int ch = 2 * i + 1; if (ch >= hn) break;
        if (ch + 1 < hn && heap[ch + 1].d < heap[ch].d) ch++;
        if (heap[ch].d >= x.d) break;
        heap[i] = heap[ch]; i = ch;
    }
    if (hn) heap[i] = x;
    return r;
}

// bucket queue (all edge costs are small integers): several times faster than the heap
#define NBK 8192
#define TELE_COST 5000     // a teleporter may be one way: finish the area first
static struct { int *c; int n, cap; } bk[NBK]; static int bk_d, bk_left;
static int use_bk;
static void hpush(int d, int c)
{
    if (!use_bk) { heap_push(d, c); return; }
    int b = d & (NBK - 1);
    if (bk[b].n >= bk[b].cap) { bk[b].cap = bk[b].cap ? bk[b].cap * 2 : 256; bk[b].c = realloc(bk[b].c, bk[b].cap * sizeof(int)); }
    bk[b].c[bk[b].n++] = c; bk_left++; hn = bk_left;
}
static hn_t hpop(void)
{
    if (!use_bk) return heap_pop();
    while (!bk[bk_d & (NBK - 1)].n) bk_d++;
    int b = bk_d & (NBK - 1); hn_t r = {bk_d, bk[b].c[--bk[b].n]}; bk_left--; hn = bk_left; return r;
}

static unsigned char *tempblk; static long *tempexp;
static int cell_of(int x, int y)
{
    int cx = (x - gx0 + CS / 2) / CS, cy = (y - gy0 + CS / 2) / CS;
    if (cx < 0) cx = 0; if (cy < 0) cy = 0; if (cx >= gw) cx = gw - 1; if (cy >= gh) cy = gh - 1;
    return IDX(cx, cy);
}

static int floor_clear(double ax, double ay, double bx, double by);
static int los_clear(double x0, double y0, double x1, double y1);
static double tp(int i, const char *name, double def)
{
    static double v[48]; static int init[48];
    if (!init[i]) { init[i] = 1; const char *e = getenv(name); v[i] = e ? atof(e) : def; }
    return v[i];
}
// DG_BOT_FAST=1: strafe/run controller that moves independently of the view angle, shoots while moving, hunts monsters
// DG_BOT_NOCHEAT=1: a real run. No cheat is typed; an item counts only when it is really gone, items that are
// refused (full health, full ammo) are left for later, health is fetched when low, the weapon fits ammo and distance.
static int nocheat(void) { static int f = -1; if (f < 0) f = getenv("DG_BOT_NOCHEAT") != NULL; return f; }
static int kill_mode(void) { static int f = -1; if (f < 0) f = getenv("DG_BOT_KILL") != NULL; return f; }
static int fast_mode(void) { static int f = -1; if (f < 0) f = getenv("DG_BOT_FAST") != NULL; return f; }
static int nocheat(void);
static unsigned char *dangerc; static int danger_gen = -1; static mobj_t *barrels[256]; static int nbarrels;
static int hurt_floor(const sector_t *s) { return s->special == 5 || s->special == 7 || s->special == 16 || s->special == 4 || s->special == 11; }
static void find_barrels(void)
{
    nbarrels = 0;
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) if (t->function.acp1 == (actionf_p1)P_MobjThinker && ((mobj_t *)t)->type == MT_BARREL && ((mobj_t *)t)->health > 0 && nbarrels < 256) barrels[nbarrels++] = (mobj_t *)t;
}
static void danger_map(void)
{
    size_t n = (size_t)gw * gh; if (!dangerc) dangerc = malloc(n); memset(dangerc, 0, n); danger_gen = grid_gen; find_barrels();
    for (int i = 0; i < nbarrels; i++) { int bx = (FI(barrels[i]->x) - gx0) / CS, by = (FI(barrels[i]->y) - gy0) / CS;
        for (int y = by - 15; y <= by + 15; y++) for (int x = bx - 15; x <= bx + 15; x++) if (x >= 0 && y >= 0 && x < gw && y < gh && (x - bx) * (x - bx) + (y - by) * (y - by) < 225) dangerc[IDX(x, y)] = 14; }
    for (size_t c = 0; c < n; c++) if (okc[c] && hurt_floor(&sectors[csecs[c]])) { int sp = sectors[csecs[c]].special; dangerc[c] += sp == 7 ? 18 : sp == 5 ? 30 : 50; }
}
static unsigned char lift_dead[2048];     // raised lift without a trigger we can reach: a wall
static int allow_drop, pass_mode;
static void dijkstra_run(int start)
{
    const int fast = fast_mode(), nc_run = nocheat();
    { mobj_t *pm = players[consoleplayer].mo; sector_t *ps = pm->subsector->sector; int si = (int)(ps - sectors);
      cur_lift_sec = (lift_s[si] && FI(ps->floorheight) - FI(lift_low[si]) > 8 && FI(pm->z) >= FI(ps->floorheight) - 8) ? si : -1; cur_lift_floor = FI(ps->floorheight); }
    size_t n = (size_t)gw * gh;
    if (!tvia) tvia = malloc(n * sizeof *tvia);
    for (size_t i = 0; i < n; i++) { dist[i] = 1 << 30; par[i] = -1; tvia[i] = -1; }
    use_bk = fast; for (int b = 0; b < NBK; b++) bk[b].n = 0; bk_d = bk_left = 0;
    hn = 0; dist[start] = 0; hpush(0, start);
    static const int dx[8] = {1, -1, 0, 0, 1, 1, -1, -1}, dy[8] = {0, 0, 1, -1, 1, -1, 1, -1};
    if (nc_run && danger_gen != grid_gen) danger_map();
    while (hn) {
        hn_t h = hpop(); int c = h.c;
        if (h.d > dist[c]) continue;
        int cx = c % gw, cy = c / gw;
        for (int k = 0; k < 8; k++) {
            int nx = cx + dx[k], ny = cy + dy[k];
            if (nx < 0 || ny < 0 || nx >= gw || ny >= gh) continue;
            int nc = IDX(nx, ny);
            if (dist[nc] <= h.d + (k < 4 ? 10 : 14) && !(nteles && (telec[c] | telec[nc]))) continue;      // cannot get shorter
            if (!okc[nc] || (tempblk && tempblk[nc] && c != start)) continue;
            if (k >= 4 && c != start && !(okc[IDX(cx + dx[k], cy)] && okc[IDX(cx, cy + dy[k])])) continue;
            if (fast && (doorc[nc] & 2)) { int ls = -1; for (int q = 0; q < 5; q++) if (lift_s[samp[nc * 5 + q]]) ls = samp[nc * 5 + q];
                if (ls >= 0 && ls < 2048 && lift_dead[ls] && csecs[c] != ls && FI(sectors[ls].floorheight) > flr[c] + 24 && FI(sectors[ls].floorheight) - FI(lift_low[ls]) > 8) continue; }
            int fc = flr[c];
            if (doorc[c] & 2) {
                int ls = samp[c * 5];
                if (lift_s[ls] && !lift_self[ls] && FI(sectors[ls].floorheight) - FI(lift_low[ls]) > 8) {
                    fc = FI(sectors[ls].floorheight);
                    if (!((doorc[nc] & 2) && samp[nc * 5] == ls) && cmin[nc] - fc < 56) continue;
                }
            }
            int up = flr[nc] - fc;
            if ((doorc[nc] & 2) && !(doorc[c] & 2)) { int ls = samp[nc * 5]; if (lift_s[ls] && !lift_self[ls] && FI(sectors[ls].floorheight) - FI(lift_low[ls]) > 8) up = FI(sectors[ls].floorheight) - fc; }
            int onlift = fast ? (lift_s[csecs[c]] || lift_s[csecs[nc]]) * 2 : ((doorc[nc] | doorc[c]) & 2);      // one of the two cells must be on the lift, not just touch it
            if (up > 24 && !onlift) continue;
            if (up > 24 && fast && lift_s[csecs[nc]] && !lift_s[csecs[c]]) {     // stepping onto a lowered lift: the body must not touch a high edge beside it
                int hi = 0; for (int q = 0; q < 5; q++) if (!lift_s[samp[nc * 5 + q]] && FI(sectors[samp[nc * 5 + q]].floorheight) > fc + 24) hi = 1;
                if (hi) continue;
            }
            if (cfl[nc] - cfl[c] > 24 && !(onlift || ((doorc[nc] | doorc[c]) & 1)) && !(fast && flr[c] - cfl[c] > 24)) continue;    // standing across a narrow gap is fine
            { int sn = csecs[nc], sc = csecs[c];
              if (sn != sc && sn < 512 && door_key[sn] >= 0 && FI(sectors[sn].ceilingheight - sectors[sn].floorheight) < 56) {
                  int okf = side_open(sn, sc);
                  if (!okf) continue;
              } }
            if (fast && (doorc[nc] & 1)) {   // thin manual door: the 8 unit grid can step over it, check all samples
                int bad = 0;
                for (int q = 0; q < 5 && !bad; q++) {
                    int sn = samp[nc * 5 + q], sc = csecs[c]; if (sn == sc || sn >= 512 || door_key[sn] < 0 || FI(sectors[sn].ceilingheight - sectors[sn].floorheight) >= 56) continue;
                    { double ox = FI(sectors[sn].soundorg.x), oy = FI(sectors[sn].soundorg.y);      // walking away from the door (we came through it) is fine
                      if (hypot(gx0 + nx * CS - ox, gy0 + ny * CS - oy) >= hypot(gx0 + cx * CS - ox, gy0 + cy * CS - oy)) continue; }
                    int okf = side_open(sn, sc), touch = 0;
                    for (int w = 0; w < sectors[sn].linecount && !okf; w++) { line_t *dl = sectors[sn].lines[w]; if (dl->backsector && (dl->frontsector == &sectors[sc] || dl->backsector == &sectors[sc])) touch = 1; }
                    if (touch && !okf) bad = 1;
                }
                if (bad) continue;
            }
            if (up < -24 && !allow_drop && !((doorc[nc] | doorc[c]) & 2)) continue;
            if (!allow_drop && !((doorc[nc] | doorc[c]) & 2) && FI(sectors[csecs[nc]].floorheight) < flr[nc] - 24) continue;
            if (allow_drop && nocheat() && hurt_floor(&sectors[csecs[nc]]) && !hurt_floor(&sectors[csecs[c]]) && FI(sectors[csecs[nc]].floorheight) < flr[nc] - 24) continue;      // never drop from dry ground into poison: no way back up
            if (pass_mode == 0 && ledge[nc] && c != start) continue;
            int cost = (ledge[nc] ? 30 : 0) + (k < 4 ? 10 : 14) + (nearw[nc] ? 6 : 0) + ((doorc[nc] & 1) ? 40 : 0) + (softc[nc] ? 25 : 0) + (solidc[nc] ? 300 : 0) + (nocheat() && hurt_floor(&sectors[csecs[nc]]) ? 400 : 0);      // poison only when there is no other way

            if (nc_run) cost += dangerc[nc];
            if (fast && (doorc[nc] & 2) && lift_s[csecs[nc]]) {     // keep clear of high edges beside a lift: the body is 32 wide and would catch on them
                static const int mx[4] = {-24, 24, 0, 0}, my[4] = {0, 0, -24, 24}; int lf = FI(lift_low[csecs[nc]]);
                for (int q = 0; q < 4; q++) { sector_t *sq = sector_at(gx0 + nx * CS + mx[q], gy0 + ny * CS + my[q]); if (!lift_s[sq - sectors] && FI(sq->floorheight) > lf + 24) cost += 40; }
            }
            if (nteles && fast && (telec[c] | telec[nc])) {
                int q = tele_cross(gx0 + cx * CS, gy0 + cy * CS, gx0 + nx * CS, gy0 + ny * CS);
                if (q >= 0 && teles[q].dest == -3) cost += 3000;
                else if (q >= 0) {
                    int dc = teles[q].dest; if (dc < 0 || (teles[q].end_room && !tele_open)) continue;
                    if (h.d + TELE_COST < dist[dc]) { dist[dc] = h.d + TELE_COST; par[dc] = c; tvia[dc] = nc; hpush(dist[dc], dc); }
                    continue;
                }
                cost += nc_run ? 150 : 12;
            }
            if (h.d + cost < dist[nc]) { dist[nc] = h.d + cost; par[nc] = c; hpush(dist[nc], nc); }
        }
    }
}

// the last searches are kept: a decision asks for the same ones (with and without drops) several times
static void dijkstra(int start)
{
    static struct { int gen, start, pass, drop, ls, lf; size_t n; int *d, *p, *t; long used; } q[4]; static long clock; if (!fast_mode()) { dijkstra_run(start); return; }
    size_t n = (size_t)gw * gh; mobj_t *pm = players[consoleplayer].mo; sector_t *ps = pm->subsector->sector; int si = (int)(ps - sectors), old = 0;
    int ls = (lift_s[si] && FI(ps->floorheight) - FI(lift_low[si]) > 8 && FI(pm->z) >= FI(ps->floorheight) - 8) ? si : -1, lf = FI(ps->floorheight);
    for (int i = 0; i < 4; i++) {
        if (q[i].used && q[i].gen == grid_gen && q[i].start == start && q[i].pass == pass_mode && q[i].drop == allow_drop && q[i].n == n && q[i].ls == ls && q[i].lf == lf) {
            q[i].used = ++clock; cur_lift_sec = ls; cur_lift_floor = lf; memcpy(dist, q[i].d, n * sizeof *dist); memcpy(par, q[i].p, n * sizeof *par); memcpy(tvia, q[i].t, n * sizeof *tvia); return;
        }
        if (q[i].used < q[old].used) old = i;
    }
    dijkstra_run(start); if (q[old].n != n) { free(q[old].d); free(q[old].p); free(q[old].t); q[old].d = malloc(n * sizeof *dist); q[old].p = malloc(n * sizeof *par); q[old].t = malloc(n * sizeof *tvia); }
    q[old].gen = grid_gen; q[old].start = start; q[old].pass = pass_mode; q[old].drop = allow_drop; q[old].n = n; q[old].ls = ls; q[old].lf = lf; q[old].used = ++clock;
    memcpy(q[old].d, dist, n * sizeof *dist); memcpy(q[old].p, par, n * sizeof *par); memcpy(q[old].t, tvia, n * sizeof *tvia);
}
// ---------------------------------------------------------------- goals
typedef struct { int x, y, type; int done; int z; mobj_t *mo; int spr, extra; } item_t;     // extra: dropped by a monster, useful but not counted
static item_t items[600]; static int nitems;
static unsigned char touched[600];     // the player stood on it (taken or refused)
static unsigned char tried[2048];
static unsigned char line_tried[8192];
static unsigned char plan_excl[8192];   // lines a plan token Y<line> keeps the bot off, also when a lift is raised (forced trigger)

enum { G_NONE, G_ITEM, G_USE, G_EXIT_USE, G_EXIT_WALK, G_WALK, G_KILL, G_STAGE, G_TIMED, G_STEP };
static int walking; static double walk_s0;
static int walk_spec(int sp) { return sp && !use_spec(sp) && !exit_normal(sp) && !exit_secret(sp) && !manual_door(sp) && sp != 39 && sp != 97 && sp != 125 && sp != 126 && sp != 48; }
static int plan_start = -1; static double dbg_tx, dbg_ty; static int dbg_j;
static int lift_ahead = -1; static double lift_ahead_d; static int path_tx_flr;
static int forced_line = -1, forced_lift = -1, forced_lift_f;
static int forced_item = -1; static long forced_until, lift_cool;
static int goal_kind = G_NONE, goal_idx = -1, goal_cell = -1;
static double goal_fx, goal_fy;         // point to face / reach
static long goal_since;
static int use_count;

static int enemies_total, kills_start;
typedef struct { mobj_t *mo; long skip_until; int fails; long aim_skip; } mon_t;      // aim_skip: do not shoot at it from here, but keep walking up to it
static mon_t mons[512]; static int nmons;
static int mon_target(mobj_t *m) { return m->health > 0 && (m->flags & MF_SHOOTABLE) && ((m->flags & MF_COUNTKILL) || m->type == MT_SKULL); }   // lost souls do not count as kills but get in the way
static int mon_alive(mobj_t *m) { return m->health > 0 && (m->flags & MF_SHOOTABLE) && (m->flags & MF_COUNTKILL); }

static void level_start_scan(void)
{
    nitems = 0; enemies_total = 0; memset(touched, 0, sizeof touched);
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {
        if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
        mobj_t *m = (mobj_t *)t;
        if (m->type == MT_SKULL && nmons < 512) mons[nmons++] = (mon_t){m, 0, 0, 0};
        if (m->flags & MF_COUNTKILL) { enemies_total++; if (nmons < 512) mons[nmons++] = (mon_t){m, 0, 0, 0}; }
        if ((m->flags & MF_SPECIAL) && nitems < 600) items[nitems++] = (item_t){FI(m->x), FI(m->y), m->type, 0, FI(m->z), m, m->sprite, (m->flags & MF_DROPPED) != 0};
    }
    memset(line_tried, 0, sizeof line_tried);
}

// cell with minimal path distance within `rad` (max-norm) of point
static int best_cell_near_z(double px, double py, int rad, int z)
{
    int best = -1, bd = 1 << 30;
    int cx0 = (int)((px - rad - gx0) / CS), cx1 = (int)((px + rad - gx0) / CS) + 1;
    int cy0 = (int)((py - rad - gy0) / CS), cy1 = (int)((py + rad - gy0) / CS) + 1;
    for (int cy = cy0; cy <= cy1; cy++) for (int cx = cx0; cx <= cx1; cx++) {
        if (cx < 0 || cy < 0 || cx >= gw || cy >= gh) continue;
        double ex = gx0 + cx * CS - px, ey = gy0 + cy * CS - py;
        if (fabs(ex) > rad || fabs(ey) > rad) continue;
        int c = IDX(cx, cy);
        if (z > -30000 && (flr[c] > z + 8 || flr[c] < z - 56)) continue;
        if (okc[c] && dist[c] < bd) { bd = dist[c]; best = c; }
    }
    return best;
}
// cell to stand in to pick up an item: within 30 units, else (touch range is 36) within 33
static int best_cell_item(double px, double py, int z)
{
    int c = best_cell_near_z(px, py, 30, z);
    return c >= 0 ? c : best_cell_near_z(px, py, 33, z);
}
static int best_cell_near(double px, double py, int rad) { return best_cell_near_z(px, py, rad, -32768); }

// standing cell in front of a line, ~24 units away, minimal path distance
static int walk_line(int sp) { return sp && !use_spec(sp) && !manual_door(sp) && !exit_secret(sp) && sp != 11; }
// another special line between the player and the switch would take the "use"
static int use_blocked(line_t *l, double x0, double y0, double x1, double y1)
{
    for (int i = 0; i < numlines; i++) {
        line_t *o = &lines[i]; if (!o->special || o == l) continue;
        double ax = FI(o->v1->x), ay = FI(o->v1->y), bx = FI(o->v2->x), by = FI(o->v2->y);
        double d0 = (bx - ax) * (y0 - ay) - (by - ay) * (x0 - ax), d1 = (bx - ax) * (y1 - ay) - (by - ay) * (x1 - ax);
        double e0 = (x1 - x0) * (ay - y0) - (y1 - y0) * (ax - x0), e1 = (x1 - x0) * (by - y0) - (y1 - y0) * (bx - x0);
        if (d0 * d1 < 0 && e0 * e1 < 0) return 1;
    }
    return 0;
}
// a shut door that only a switch elsewhere opens (or a wall that moves) lies between the point and the line
static int shut_between(double x, double y, double nx, double ny, double off)
{
    for (double d = 2; d < off; d += 4) {
        sector_t *s = R_PointInSubsector((fixed_t)((x - nx * d) * FRACUNIT), (fixed_t)((y - ny * d) * FRACUNIT))->sector;
        if (FI(s->ceilingheight - s->floorheight) < 56 && door_key[s - sectors] < 0) return 1;
    }
    return 0;
}
static int stand_cell_for_line(line_t *l, double *fx, double *fy)
{
    double ax = FI(l->v1->x), ay = FI(l->v1->y), bx = FI(l->v2->x), by = FI(l->v2->y);
    double mx = (ax + bx) / 2, my = (ay + by) / 2, dx = bx - ax, dy = by - ay, len = sqrt(dx * dx + dy * dy);
    if (len < 1) return -1;
    double nx = dy / len, ny = -dx / len;       // front side normal
    int best = -1, bd = 1 << 30;
    for (int side = 0; side < 2; side++) {
        if (side == 1 && (l->sidenum[1] == -1 || (nocheat() && !walk_line(l->special)))) break;      // a switch works from its front only
        if (nocheat() && walk_spec(l->special) && l->backsector && (side ? l->frontsector->floorheight - l->backsector->floorheight : l->backsector->floorheight - l->frontsector->floorheight) > 24 * FRACUNIT) continue;      // the edge of a ledge: crossed from above only
        double sx = side ? -nx : nx, sy = side ? -ny : ny;
        for (double off = fast_mode() ? 16 : 20; off <= (fast_mode() && !walk_line(l->special) ? (is_d2() ? 50 : 34) : 44); off += fast_mode() ? 4 : 6)      // use reaches 64 units
            for (double al = -0.5; al <= 0.5; al += 0.25) {
                double px = mx + sx * off + dx / len * al * fmin(len, 40), py = my + sy * off + dy / len * al * fmin(len, 40);
                int cx = (int)((px - gx0 + CS / 2) / CS), cy = (int)((py - gy0 + CS / 2) / CS);
                if (cx < 0 || cy < 0 || cx >= gw || cy >= gh) continue;
                int c = IDX(cx, cy);
                if (okc[c] && dist[c] < bd && !(nocheat() && walk_line(l->special) && shut_between(gx0 + cx * CS, gy0 + cy * CS, sx, sy, off)) && !(fast_mode() && !walk_line(l->special) && use_blocked(l, gx0 + cx * CS, gy0 + cy * CS, mx, my))) { bd = dist[c]; best = c; }
            }
    }
    *fx = mx; *fy = my;
    return best;
}

static long cur_tic;
static int one_shot(int s)
{
    static const unsigned char t[] = {2,4,5,7,8,9,10,14,15,18,19,20,21,22,23,24,29,30,31,32,33,34,36,37,38,40,47,53,55,56,58,59,71,100,101,102,103,108,109,111,112,118,119,121,122,127,130,131,133,135,137,140};
    for (size_t i = 0; i < sizeof t; i++) if (t[i] == s) return 1;
    return 0;
}
static int close_spec(int s) { return s == 3 || s == 42 || s == 50 || s == 75 || s == 107 || s == 110 || s == 113 || s == 116       // closes doors
        || s == 6 || s == 25 || s == 49 || s == 73 || s == 77 || s == 141 || s == 41 || s == 43 || s == 44 || s == 72 || s == 57 || s == 74       // crushers
        || s == 12 || s == 13 || s == 17 || s == 35 || s == 79 || s == 80 || s == 81 || s == 104 || s == 138 || s == 139; }   // lights: never wanted
static short sp_item[600], sp_mon[512], sp_line[8192];     // tics spent per goal
static unsigned char oneway_item[600], oneway_line[8192]; static int allow_oneway;   // reachable only by a drop without a way back
static int pick_cost, force_levers;   // force_levers: everything is done but the exit is not reachable
static long item_later[600];       // refused at the moment: do not go there before this tic
static int item_exists(int i)
{
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) if ((mobj_t *)t == items[i].mo)
        return t->function.acp1 == (actionf_p1)P_MobjThinker && (items[i].mo->flags & MF_SPECIAL) && items[i].mo->type == (mobjtype_t)items[i].type;
    return 0;
}
static int is_key(int spr) { return spr == SPR_BKEY || spr == SPR_YKEY || spr == SPR_RKEY || spr == SPR_BSKU || spr == SPR_YSKU || spr == SPR_RSKU; }
static int is_health(int spr) { return spr == SPR_STIM || spr == SPR_MEDI || spr == SPR_SOUL; }
// would the game give it to us right now?
static int item_accepted(int i)
{
    int hp = end_health, ar = end_armor;
    switch (items[i].spr) {
    case SPR_STIM: case SPR_MEDI: return hp < 100;
    case SPR_ARM1: return ar < 100;
    case SPR_ARM2: return ar < 200;
    }
    int full = players[consoleplayer].maxammo[am_clip]; (void)full;
    static const struct { int spr, ammo, weapon; } t[] = {{SPR_CLIP, am_clip, -1}, {SPR_AMMO, am_clip, -1}, {SPR_SHEL, am_shell, -1}, {SPR_SBOX, am_shell, -1}, {SPR_ROCK, am_misl, -1}, {SPR_BROK, am_misl, -1}, {SPR_CELL, am_cell, -1}, {SPR_CELP, am_cell, -1},
        {SPR_SHOT, am_shell, wp_shotgun}, {SPR_SGN2, am_shell, wp_supershotgun}, {SPR_MGUN, am_clip, wp_chaingun}, {SPR_LAUN, am_misl, wp_missile}, {SPR_PLAS, am_cell, wp_plasma}, {SPR_BFUG, am_cell, wp_bfg}, {SPR_CSAW, -1, wp_chainsaw}};
    for (unsigned k = 0; k < sizeof t / sizeof *t; k++) if (t[k].spr == items[i].spr)
        return (t[k].weapon >= 0 && !(end_weapons >> t[k].weapon & 1)) || (t[k].ammo >= 0 && end_ammo[t[k].ammo] < players[consoleplayer].maxammo[t[k].ammo]);
    return 1;
}
static int mons_left(void) { int n = 0; for (int i = 0; i < nmons; i++) n += mon_alive(mons[i].mo) && mons[i].fails <= 4; return n; }
static struct { int kind, a, b; } route[400]; static int nroute;
// Rd<x>,<y> in the plan: save this item until all monsters are gone (it is close to the exit, others like it are not)
static int saved_item(int i)
{
    for (int r = 0; r < nroute; r++) if (route[r].kind == 'd' && abs(items[i].x - route[r].a) < 8 && abs(items[i].y - route[r].b) < 8) return 1;
    return 0;
}
// would the game let us pick it up right now?
static int in_poison_at(double x, double y);
static int item_wanted(int i)
{
    if (!nocheat()) return 1;
    if (in_poison_at(items[i].x, items[i].y)) return 0;      // a pickup in poison is left for the end (see in_poison_at)
    if (cur_tic < item_later[i]) return 0;
    static int nskip = -1, sx[64], sy[64];       // DG_BOT_SKIP=x,y;x,y..: these may stay where they are
    if (nskip < 0) { nskip = 0; const char *e = getenv("DG_BOT_SKIP"); while (e && *e && nskip < 64) { if (sscanf(e, "%d,%d", &sx[nskip], &sy[nskip]) == 2) nskip++; e = strchr(e, ';'); if (e) e++; } }
    for (int k = 0; k < nskip; k++) if (abs(items[i].x - sx[k]) < 8 && abs(items[i].y - sy[k]) < 8) return 0;
    player_t *p = &players[consoleplayer];
    if (is_d2() && !items[i].extra && !touched[i] && (!mons_left() || hypot(items[i].x - FI(p->mo->x), items[i].y - FI(p->mo->y)) < tp(41, "P_TOUCH", 450))) return 1;      // never touched: walk over it while near, the rest once the level is clear
    if (saved_item(i) && mons_left() && p->health > 40) return 0;
    if (item_later[i] && !mons_left() && all_done_tic && cur_tic - all_done_tic > 5000 && !(is_health(items[i].spr) && p->health < 60)) return 0;      // it was refused once (full) and the level is clear: it may stay
    switch (items[i].spr) {
    case SPR_STIM: return p->health < 100 && (p->health <= 88 || !mons_left());
    case SPR_MEDI: return p->health < 100 && (p->health <= 72 || !mons_left());      // while there are monsters: only when it is not wasted
    case SPR_ARM1: return p->armorpoints < 100;
    case SPR_ARM2: return p->armorpoints < 200;
    case SPR_CLIP: case SPR_AMMO: return p->ammo[am_clip] < p->maxammo[am_clip];
    case SPR_SHEL: case SPR_SBOX: return p->ammo[am_shell] < p->maxammo[am_shell];
    case SPR_ROCK: case SPR_BROK: return p->ammo[am_misl] < p->maxammo[am_misl];
    case SPR_CELL: case SPR_CELP: return p->ammo[am_cell] < p->maxammo[am_cell];
    case SPR_SHOT: return !p->weaponowned[wp_shotgun] || p->ammo[am_shell] < p->maxammo[am_shell];
    case SPR_SGN2: return !p->weaponowned[wp_supershotgun] || p->ammo[am_shell] < p->maxammo[am_shell];
    case SPR_MGUN: return !p->weaponowned[wp_chaingun] || p->ammo[am_clip] < p->maxammo[am_clip];
    case SPR_LAUN: return !p->weaponowned[wp_missile] || p->ammo[am_misl] < p->maxammo[am_misl];
    case SPR_PLAS: return !p->weaponowned[wp_plasma] || p->ammo[am_cell] < p->maxammo[am_cell];
    case SPR_BFUG: return !p->weaponowned[wp_bfg] || p->ammo[am_cell] < p->maxammo[am_cell];
    case SPR_CSAW: return !p->weaponowned[wp_chainsaw];
    }
    return 1;
}
// moving platforms that a stop line has halted: their start line may be used again
static int restart_plats(void)
{
    static unsigned char again[8192]; int n = 0;
    for (int i = 0; i < numlines && i < 8192; i++) if (lines[i].special == 87 && line_tried[i] && again[i] < 3)
        for (int s = 0; s < numsectors; s++) if (sectors[s].tag == lines[i].tag && sectors[s].specialdata && ((plat_t *)sectors[s].specialdata)->status == in_stasis) { line_tried[i] = 0; sp_line[i] = 0; again[i]++; n++; break; }
    return n;
}
// a repeatable switch or walk-over line opened a door that is shut again: it may be used again
static void reopen_doors(void)
{
    static unsigned char again[8192];
    for (int i = 0; i < numlines && i < 8192; i++) {
        int sp = lines[i].special;
        if (!line_tried[i] || again[i] >= 3 || (sp != 61 && sp != 63 && sp != 114 && sp != 115 && sp != 86 && sp != 90 && sp != 105 && sp != 106)) continue;
        for (int s = 0; s < numsectors; s++) if (sectors[s].tag == lines[i].tag && !sectors[s].specialdata && FI(sectors[s].ceilingheight - sectors[s].floorheight) < 56) { line_tried[i] = 0; sp_line[i] = 0; again[i]++; break; }
    }
}
// would "use" right now hit a door that already stands open? Using it again closes it, possibly for good (D1 on the other side)
static int use_ok(void)
{
    if (!nocheat()) return 1;
    mobj_t *mo = players[consoleplayer].mo; double a = (double)mo->angle * 2 * M_PI / 4294967296.0, x0 = mo->x / 65536.0, y0 = mo->y / 65536.0, x1 = x0 + 64 * cos(a), y1 = y0 + 64 * sin(a), bu = 2; int bl = -1;
    for (int i = 0; i < numlines; i++) {
        line_t *l = &lines[i]; if (!l->special) continue;
        double ax = FI(l->v1->x), ay = FI(l->v1->y), dx = FI(l->v2->x) - ax, dy = FI(l->v2->y) - ay, den = (x1 - x0) * dy - (y1 - y0) * dx; if (fabs(den) < 1e-6) continue;
        double u = ((ax - x0) * dy - (ay - y0) * dx) / den, w = ((ax - x0) * (y1 - y0) - (ay - y0) * (x1 - x0)) / den;
        if (u >= 0 && u <= 1 && w >= 0 && w <= 1 && u < bu) { bu = u; bl = i; }
    }
    if (bl < 0) return 1;
    int sp = lines[bl].special; if (sp != 1 && sp != 26 && sp != 27 && sp != 28 && sp != 117) return 1;
    sector_t *sc = lines[bl].backsector; if (!sc) return 1;
    vldoor_t *d = sc->specialdata; if (d) return d->direction == -1;      // a second press sends a door that is still opening down again
    return FI(sc->ceilingheight - sc->floorheight) < 56;
}
// DG_BOT_BIAS="x,y,w;x,y,w": things within 450 units of x,y count as w units further away (negative: nearer). Shapes the route
static int route_bias(int x, int y)
{
    static int n = -1, bx[32], by[32], bw[32];
    if (n < 0) { n = 0; const char *e = getenv("DG_BOT_BIAS"); while (e && *e && n < 32) { if (sscanf(e, "%d,%d,%d", &bx[n], &by[n], &bw[n]) == 3) n++; e = strchr(e, ';'); if (e) e++; } }
    int b = 0; for (int i = 0; i < n; i++) if (hypot(x - bx[i], y - by[i]) < 450) b += bw[i];
    return b;
}
static int have_key_for(int sp);
static int pick_goal(int stage)
{
    player_t *p = &players[consoleplayer]; mobj_t *mo = p->mo;
    if (forced_line >= 0 && cur_tic >= forced_until) forced_line = -1;
    if (stage == 0 && forced_line >= 0) {
        line_t *fl = &lines[forced_line]; double tx, ty; int c = stand_cell_for_line(fl, &tx, &ty);
        if (c >= 0 && dist[c] < (1 << 30)) { goal_kind = use_spec(fl->special) ? G_USE : G_WALK; walking = 0; goal_idx = forced_line; goal_cell = c; goal_fx = tx; goal_fy = ty; return 1; }
    }
    if (stage == 0 && forced_item >= 0) {
        if (items[forced_item].done || cur_tic >= forced_until) forced_item = -1;
        else {
            int c = best_cell_item(items[forced_item].x, items[forced_item].y, items[forced_item].z);
            if (c >= 0) { goal_kind = G_ITEM; goal_idx = forced_item; goal_cell = c; goal_fx = items[forced_item].x; goal_fy = items[forced_item].y; return 1; }
        }
    }
    // 1. nearest reachable untouched pickup
    int best = -1, bd = 1 << 30, bc = -1;
    for (int i = 0; i < nitems; i++) {
        if (items[i].done || tried[i] || (oneway_item[i] && allow_drop && !allow_oneway) || !item_wanted(i)) continue;
        int c = best_cell_item(items[i].x, items[i].y, items[i].z);
        if (nocheat() && c >= 0 && dist[c] < (1 << 30)) {      // badly hurt: health first, however far; dropped things only when close
            int hp = players[consoleplayer].health, need = hp < tp(15, "P_LOWHP", 45) && is_health(items[i].spr);
            if (items[i].extra && dist[c] > 600 && !need) continue;
            if (need && dist[c] - 1000000 < bd) { bd = dist[c] - 1000000; best = i; bc = c; }
            if (need) continue;
        }
        if (nocheat() && !is_d2() && gameepisode == 1 && gamemap == 8 && items[i].spr == SPR_PINS) { if (c >= 0 && dist[c] < (1 << 30) && best < 0) { bd = 900000; best = i; bc = c; } continue; }      // invisibility: right before the end room
        if (c >= 0 && dist[c] < (1 << 30)) { int dc = dist[c] + route_bias(items[i].x, items[i].y); if (dc < 1) dc = 1 + dist[c] / 50; if (dc < bd) { bd = dc; best = i; bc = c; } }
    }
    pick_cost = bd < 0 ? bd + 1000000 : bd; if (bd < 0) pick_cost = pick_cost / 10;
    if (stage == 0 && best >= 0) { goal_kind = G_ITEM; goal_idx = best; goal_cell = bc; goal_fx = items[best].x; goal_fy = items[best].y; return 1; }
    // 2. anything unreachable left? then try switches / doors; otherwise exit
    if (stage == 0) { goal_kind = G_NONE; return 0; }
    int unreach = 0;
    for (int i = 0; i < nitems; i++) if (!items[i].done && !tried[i]) unreach++;
    (void)mo;
    if (stage == 1 && (unreach || force_levers)) {
        int bl = -1; bd = 1 << 30; double fx = 0, fy = 0; int cell = -1;
        if (nocheat()) reopen_doors();
        for (int lifts = 0; lifts < 2 && bl < 0; lifts++) for (int i = 0; i < numlines && i < 8192; i++) {      // no cheats: lift levers last, lifts are called when a path needs them
            line_t *l = &lines[i];
            if (nocheat() && lift_spec(l->special) != lifts) continue;
            if (line_tried[i] || !use_spec(l->special) || (is_d2() && !have_key_for(l->special)) || (fast_mode() && own_door(l)) || (fast_mode() && close_spec(l->special)) || (oneway_line[i] && allow_drop && !allow_oneway)) continue;
            double tx, ty; int c = stand_cell_for_line(l, &tx, &ty);
            if (c >= 0 && dist[c] < bd) { bd = dist[c]; bl = i; cell = c; fx = tx; fy = ty; }
        }
        if (bl >= 0) { goal_kind = G_USE; goal_idx = bl; goal_cell = cell; goal_fx = fx; goal_fy = fy; return 1; }
        bd = 1 << 30;
        for (int i = 0; i < numlines && i < 8192; i++) {
            line_t *l = &lines[i];
            if (nocheat() && lift_spec(l->special)) continue;
            if (line_tried[i] || !walk_spec(l->special) || (fast_mode() && !l->backsector) || (fast_mode() && close_spec(l->special)) || (oneway_line[i] && allow_drop && !allow_oneway)) continue;
            double tx, ty; int c = stand_cell_for_line(l, &tx, &ty);
            if (c >= 0 && dist[c] < bd) { bd = dist[c]; bl = i; cell = c; fx = tx; fy = ty; }
        }
        if (bl >= 0 && walk_spec(lines[bl].special)) { goal_kind = G_WALK; walking = 0; goal_idx = bl; goal_cell = cell; goal_fx = fx; goal_fy = fy; return 1; }
    }
    // 3. exit
    if (stage == 1) { goal_kind = G_NONE; return 0; }
    {
        int bl = -1, kind = 0; bd = 1 << 30; double fx = 0, fy = 0; int cell = -1;
        for (int i = 0; i < numlines && i < 8192; i++) {
            line_t *l = &lines[i];
            if (!exit_normal(l->special) && !(tele_open && (l->special == 97 || l->special == 39))) continue;
            if (plan_excl[i]) continue;      // Y<line> in the plan: not as the exit goal (the plan's own step uses it)
            double tx, ty;
            int c;
            if (l->special == 11 || l->special == 51) c = stand_cell_for_line(l, &tx, &ty);
            else { c = best_cell_near((FI(l->v1->x) + FI(l->v2->x)) / 2, (FI(l->v1->y) + FI(l->v2->y)) / 2, 24); tx = (FI(l->v1->x) + FI(l->v2->x)) / 2; ty = (FI(l->v1->y) + FI(l->v2->y)) / 2; }
            if (c >= 0 && dist[c] < bd) { bd = dist[c]; bl = i; cell = c; fx = tx; fy = ty; kind = l->special == 11 || l->special == 51 ? G_EXIT_USE : G_EXIT_WALK; }
        }
        if (bl >= 0) { goal_kind = kind; goal_idx = bl; goal_cell = cell; goal_fx = fx; goal_fy = fy; return 1; }
    }
    goal_kind = G_NONE; return 0;
}

// ---------------------------------------------------------------- control
#define BAM2DEG(a) ((double)(int32_t)(a) * 360.0 / 4294967296.0)
static angle_t ang_to(double dx, double dy) { double a = atan2(dy, dx); if (a < 0) a += 2 * M_PI; return (angle_t)(uint32_t)(a / (2 * M_PI) * 4294967296.0); }
static int turn_held, fwd_cnt;
static long last_use_tic = -100, stuck_since;
static double lastx, lasty; static long lastpos_tic;
static int stuck_stage;
static long wait_until, back_until, fire_until;

static long verb_from = -1;
static int map_target = 11;
static int phase;       // 0 menu, 1 wait level, 2 cheats, 3 wait clev, 4 play, 5 done
static long phase_tic;
static long done_tic;
static int cheat_ok;
static long next_plan, level_t0;

static void release_all(long tic)
{
    emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_LEFTARROW); emit(tic, 0, KEY_RIGHTARROW); emit(tic, 0, KEY_DOWNARROW);
    emit(tic, 0, KEY_STRAFE_L); emit(tic, 0, KEY_STRAFE_R);
    emit(tic, 0, KEY_RSHIFT); emit(tic, 0, KEY_USE); emit(tic, 0, KEY_FIRE);
}

static int los_clear(double x0, double y0, double x1, double y1)
{
    double d = hypot(x1 - x0, y1 - y0); int n = (int)(d / 4) + 1;
    for (int i = 1; i <= n; i++) {
        double t = (double)i / n;
        int c = cell_of((int)(x0 + (x1 - x0) * t), (int)(y0 + (y1 - y0) * t));
        if (!okc[c] || softc[c] || solidc[c]) return 0;
        if (tempblk && tempblk[c]) return 0;
        if (doorc[c] & 1) return 0;
        if (nocheat() && dangerc && dangerc[c] >= 18 && !hurt_floor(players[consoleplayer].mo->subsector->sector)) return 0;
    }
    if (nteles && fast_mode() && tele_cross(x0, y0, x1, y1) >= 0) return 0;
    return 1;
}

static int plan_rush_next(void);
static long fight_until; static mobj_t *fight_target;
static mobj_t *aim_mo; static int aim_hold;
static int boss_later(mobj_t *m);
static int timed_run;      // full speed, no shooting stops
static int in_end_room(void) { return nocheat() && players[consoleplayer].mo->subsector->sector->special == 11; }
static long leave_until, crush_wait = -100; static mobj_t *last_target;
static long retreat_until; static mobj_t *retreat_from;
static void aim_update(long tic)
{
    // nearest visible living monster
    static long since; static mobj_t *last; static int hp0;
    mobj_t *mo = players[consoleplayer].mo; aim_mo = NULL; aim_hold = 0; double bd = 1100;
    if (!timed_run && fight_target && tic < fight_until && fight_target->type == MT_BARREL && fight_target->health > 0) { aim_mo = fight_target; aim_hold = 1; return; }      // a barrel is in the way
    for (int i = 0; i < nmons; i++) {
        mobj_t *m = mons[i].mo; if (!mon_target(m) || tic < mons[i].aim_skip || boss_later(m)) continue;
        double d = hypot((m->x - mo->x) / 65536.0, (m->y - mo->y) / 65536.0);
        if (in_end_room()) {      // every tic costs health there: least turning first
            double da = fabs(BAM2DEG(ang_to((m->x - mo->x) / 65536.0, (m->y - mo->y) / 65536.0) - mo->angle));
            double noise = ((i * 7919 + (int)tp(25, "P_ENDSEED", 0) * 104729) % 1000) / 1000.0 * tp(26, "P_ENDNOISE", 0);
            d = noise + d * tp(21, "P_ENDDIST", 0.5) + da * tp(22, "P_ENDTURN", 3) - (m == last_target ? 60 : 0);
        }
        if (d < bd && P_CheckSight(mo, m)) { bd = d; aim_mo = m; }
    }
    last_target = aim_mo;
    if (in_end_room() && aim_mo) { aim_hold = 1; return; }
    if (nocheat() && !timed_run) {      // barrels: blow them up from a safe distance, first those with a monster beside them
        static long scan = -100; if (tic - scan > 35) { scan = tic; find_barrels(); }
        double bb = 1e9; mobj_t *bm = NULL; mobj_t *mine = NULL;
        for (int i = 0; i < nbarrels; i++) {
            mobj_t *b = barrels[i]; if (b->type != MT_BARREL || b->health <= 0 || !(b->flags & MF_SHOOTABLE)) continue;
            double d = hypot((b->x - mo->x) / 65536.0, (b->y - mo->y) / 65536.0); if (d < 160 || d > 650) continue;
            int near_m = aim_mo && hypot((b->x - aim_mo->x) / 65536.0, (b->y - aim_mo->y) / 65536.0) < 110;
            if (aim_mo && !near_m) continue;
            if (is_d2() && !near_m) continue;
            if (d < bb && P_CheckSight(mo, b)) { bb = d; bm = b; }
        }
        (void)mine; static mobj_t *lastb; static long bsince; if (bm != lastb) { lastb = bm; bsince = tic; }
        if (bm && tic - bsince < 70) { aim_mo = bm; aim_hold = 1; return; }
    }
    static short aimed[512], ahp[512];     // tics aimed at each monster without hurting it (targets may alternate)
    if (aim_mo && !timed_run) for (int i = 0; i < nmons; i++) if (mons[i].mo == aim_mo) {
        if (aim_mo->health < ahp[i] || !ahp[i]) aimed[i] = 0;
        ahp[i] = aim_mo->health;
        if (++aimed[i] > 200) { aimed[i] = 0; mons[i].aim_skip = tic + 300; aim_mo = NULL; return; }
        break;
    }
    if (aim_mo != last) { last = aim_mo; since = tic; hp0 = aim_mo ? aim_mo->health : 0; }
    if (aim_mo && tic - since > 250 && aim_mo->health < hp0 - 100) { since = tic; hp0 = aim_mo->health; }   // big ones take time
    if (aim_mo && !timed_run) {
        aim_hold = kill_mode() && bd < tp(9, "P_HOLD", 900);
        if (tic - since > 260) for (int i = 0; i < nmons; i++) if (mons[i].mo == aim_mo) { mons[i].aim_skip = tic + 300; aim_mo = NULL; aim_hold = 0; break; }
    }
}
// Doom 2: the cheapest weapon that does the job. Shells and rockets are kept for what is worth them.
static int d2_weapon(double d)
{
    player_t *p = &players[consoleplayer]; int hp = aim_mo->type == MT_BARREL ? 20 : aim_mo->health, big = aim_mo->info->spawnhealth >= 500;
    int saw = p->weaponowned[wp_chainsaw], sg = p->weaponowned[wp_shotgun] && p->ammo[am_shell] > 0, ssg = p->weaponowned[wp_supershotgun] && p->ammo[am_shell] > 1;
    int cg = p->weaponowned[wp_chaingun] && p->ammo[am_clip] > 0, pi = p->ammo[am_clip] > 0, rl = p->weaponowned[wp_missile] && p->ammo[am_misl] > 0;
    int pl = p->weaponowned[wp_plasma] && p->ammo[am_cell] > 0, bfg = p->weaponowned[wp_bfg] && p->ammo[am_cell] >= 40;
    int melee = aim_mo->type == MT_SERGEANT || aim_mo->type == MT_SHADOWS || (p->powers[pw_strength] && !big);
    if (bfg && aim_mo->info->spawnhealth >= 700 && hp > 500 && d < tp(32, "P_BFG", 600)) return wp_bfg;
    if (melee && d < tp(38, "P_SAWDIST", 130) && p->health > 40) { if (p->powers[pw_strength]) return wp_fist; if (saw) return wp_chainsaw; }
    if (big && hp > 150) {
        if (pl) return wp_plasma;
        if (rl && d > 220) return wp_missile;
    }
    if (rl && d > 250 && d < 1000 && hp >= tp(20, "P_ROCKET", 600)) return wp_missile;
    if (pl && (p->health < 40 || hp > 300)) return wp_plasma;
    if (ssg && d < tp(39, "P_SSGDIST", 350) && hp > 60) return wp_supershotgun;
    if (sg && d < tp(16, "P_SGDIST", 500) && hp > 25) return wp_shotgun;
    if (cg) return wp_chaingun;
    if (sg) return wp_shotgun;
    if (ssg) return wp_supershotgun;
    if (pi) return wp_pistol;
    if (rl && d > 200) return wp_missile;
    if (pl) return wp_plasma;
    if (bfg) return wp_bfg;
    return saw ? wp_chainsaw : wp_fist;
}
// Would the shot hit? The game's own aim trace must find a monster along the view, within what this weapon can do there.
static int d2_fire(double want)
{
    player_t *p = &players[consoleplayer]; mobj_t *mo = p->mo; int w = p->readyweapon;
    double d = hypot((aim_mo->x - mo->x) / 65536.0, (aim_mo->y - mo->y) / 65536.0), half = BAM2DEG(ang_to(d, aim_mo->radius / 65536.0));
    if (p->pendingweapon != wp_nochange) return 0;
    if (w == wp_fist || w == wp_chainsaw) { if (d > aim_mo->radius / 65536.0 + 60 || fabs(want) > 20) return 0; }
    else if (fabs(want) > half * 0.8 + 0.5) return 0;
    P_AimLineAttack(mo, mo->angle, w == wp_fist || w == wp_chainsaw ? MELEERANGE + FRACUNIT : 32 * 64 * FRACUNIT);
    if (!linetarget || !((linetarget->flags & MF_COUNTKILL) || linetarget->type == MT_SKULL || linetarget == aim_mo)) return 0;
    if (w == wp_shotgun) return d < 900;
    if (w == wp_supershotgun) return d < 450;
    if (w == wp_missile) return d > 180 && hypot((linetarget->x - mo->x) / 65536.0, (linetarget->y - mo->y) / 65536.0) > 180;
    if ((w == wp_pistol || w == wp_chaingun) && d > tp(40, "P_TAP", 250))      // far away: only the first shots go where we look
        return p->psprites[ps_weapon].state == &states[weaponinfo[w].readystate] && d < 1600;
    return 1;
}
static long weapon_tic; static char weapon_down;       // the weapon key being pressed
// levers that are shot only react to bullets and shells: take such a weapon in hand first
static int bullet_weapon(long tic)
{
    player_t *p = &players[consoleplayer]; weapontype_t w = p->readyweapon;
    if (weapon_down && tic >= weapon_tic + 3) { emit(tic, 0, weapon_down); weapon_down = 0; }
    if (p->pendingweapon != wp_nochange) return 0;
    if (w == wp_pistol || w == wp_chaingun || w == wp_shotgun || w == wp_supershotgun) return 1;
    int k = p->ammo[am_clip] > 0 ? (p->weaponowned[wp_chaingun] ? '4' : '2') : p->ammo[am_shell] > 1 ? '3' : 0;
    if (!k) return 1;
    if (!weapon_down && tic - weapon_tic >= 20) { weapon_tic = tic; weapon_down = k; emit(tic, 1, k); }
    return 0;
}
static void choose_weapon(long tic, double d)
{
    player_t *p = &players[consoleplayer];
    if (weapon_down && tic >= weapon_tic + 3) { emit(tic, 0, weapon_down); weapon_down = 0; }
    if (!nocheat() || tic - weapon_tic < 20 || p->pendingweapon != wp_nochange) return;
    if (is_d2()) {
        if (!aim_mo) return;      // keep what is in the hands until there is something to shoot
        int w = d2_weapon(d), k = w == wp_supershotgun || w == wp_shotgun ? '3' : w == wp_chainsaw ? '8' : w == wp_fist ? '1' : '1' + w;
        if ((int)p->readyweapon != w) { weapon_tic = tic; weapon_down = k; emit(tic, 1, k); }
        return;
    }
    if (tele_open && !aim_mo && goal_kind == G_EXIT_WALK && !is_d2() && gamemap == 8 && !in_end_room() && p->weaponowned[wp_missile]) { if (p->readyweapon != wp_missile) { weapon_tic = tic; weapon_down = '5'; emit(tic, 1, '5'); } return; }      // enter the end room with the launcher ready
    int w = wp_fist; char k = '1';
    if (p->weaponowned[wp_chainsaw]) w = wp_chainsaw;
    if (p->ammo[am_clip] > 0) { w = wp_pistol; k = '2'; }
    if (p->weaponowned[wp_chaingun] && p->ammo[am_clip] > 0) { w = wp_chaingun; k = '4'; }
    if (p->weaponowned[wp_shotgun] && p->ammo[am_shell] > 0 && (d < tp(16, "P_SGDIST", 500) || w == wp_fist)) { w = wp_shotgun; k = '3'; }
    if (p->weaponowned[wp_missile] && p->ammo[am_misl] > 0) {
        double rd = in_end_room() ? tp(19, "P_ENDROCKET", 150) : aim_mo && aim_mo->info->spawnhealth >= 400 ? tp(24, "P_BIGROCKET", 200) : tp(20, "P_ROCKET", 99999);      // rockets hurt us too within 128 units
        if (d > rd && d < 1000 && !(in_end_room() && (int)p->readyweapon == wp_missile && d < rd - 30)) { w = wp_missile; k = '5'; }
        else if (in_end_room()) { w = p->weaponowned[wp_chaingun] ? wp_chaingun : w; k = w == wp_chaingun ? '4' : k; }
    }
    if (p->weaponowned[wp_plasma] && p->ammo[am_cell] > 5 && aim_mo && aim_mo->type != MT_BARREL && !in_end_room()) {      // plasma for the big ones, or when it gets dangerous
        int big = aim_mo->info->spawnhealth >= (int)tp(29, "P_PLASMA", 400);
        if ((big && w != wp_missile) || p->health < 50) { w = wp_plasma; k = '6'; }
    }
    if (p->weaponowned[wp_bfg] && p->ammo[am_cell] >= 40 && aim_mo && aim_mo->info->spawnhealth >= 3000 && d < tp(32, "P_BFG", 500)) { w = wp_bfg; k = '7'; }
    if ((int)p->readyweapon != w) { weapon_tic = tic; weapon_down = k; emit(tic, 1, k); }
}
static void turn_to(long tic, double want_deg, int run)
{
    // run key: 1.76 deg/tic for the first tics of a turn, then 7.03 (3.52 without run)
    double e = want_deg, rate = turn_held + 1 < 6 ? 1.76 : (run ? 7.03 : 3.52); int turn = 0;
    if (e > rate * 0.6) turn = 1; else if (e < -rate * 0.6) turn = -1;
    emit(tic, turn > 0, KEY_LEFTARROW); emit(tic, turn < 0, KEY_RIGHTARROW); turn_held = turn ? turn_held + 1 : 0;
}
static int face_travel;    // a closed door is ahead: look where we go
// how close do the shots in the air come if we go this way for the next 24 tics?
// dodging costs time (it keeps the bot from closing in and aiming): only against the big ones, or when badly hurt
static double evade(void)
{
    static double w = -1; static long until; if (w < 0) w = tp(31, "P_EVADE", 1);
    int big = aim_mo && aim_mo->type != MT_BARREL && aim_mo->info->spawnhealth >= (int)tp(34, "P_EVADEHP", 1000);
    if (big || players[consoleplayer].health < tp(35, "P_EVADELOW", 35)) until = cur_tic + 70;
    return cur_tic < until ? w : 0;
}
static double shot_cost(double vx, double vy)
{
    mobj_t *mo = players[consoleplayer].mo; double px = mo->x / 65536.0, py = mo->y / 65536.0, mx = mo->momx / 65536.0, my = mo->momy / 65536.0;
    double c = 0;
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {
        if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
        mobj_t *m = (mobj_t *)t; if (!(m->flags & MF_MISSILE) || m->target == mo) continue;
        double qx = m->x / 65536.0, qy = m->y / 65536.0, ux2 = m->momx / 65536.0, uy2 = m->momy / 65536.0; if (hypot(qx - px, qy - py) > 700) continue;
        double mvx = mx, mvy = my, x = px, y = py, best = 1e9, bt = 0;
        for (int q = 1; q <= 24; q++) { mvx += (vx - mvx) * 0.15; mvy += (vy - mvy) * 0.15; x += mvx; y += mvy; double e = hypot(qx + ux2 * q - x, qy + uy2 * q - y); if (e < best) { best = e; bt = q; } }
        double r = m->type == MT_ROCKET ? 60 : 40; if (best < r) c += (r - best) * (m->type == MT_ROCKET ? 5 : 1) * (1 + 4 / (bt + 1));
    }
    return c;
}
static void drive(long tic, double tx, double ty, double vmax)
{
    mobj_t *mo = players[consoleplayer].mo;
    double px = mo->x / 65536.0, py = mo->y / 65536.0, dx = tx - px, dy = ty - py, d = hypot(dx, dy);
    double mx = mo->momx / 65536.0, my = mo->momy / 65536.0;
    double v = timed_run ? vmax : fmin(vmax, d / tp(10, "P_DIV", 6) + 2);
    mobj_t *badb = NULL;
    if (nocheat()) for (int i = 0; i < nbarrels; i++) if (barrels[i]->type == MT_BARREL && barrels[i]->health > 0 && hypot((barrels[i]->x - mo->x) / 65536.0, (barrels[i]->y - mo->y) / 65536.0) < 140) badb = barrels[i];
    int unsafe = nocheat() && (hurt_floor(mo->subsector->sector) || badb);
    if (aim_hold && aim_mo && !timed_run && !face_travel && !(unsafe && d > 12 && !(aim_mo->type == MT_BARREL && !badb))) v = 0;
    if (tic < retreat_until && retreat_from->type == MT_BARREL && hypot(px - retreat_from->x / 65536.0, py - retreat_from->y / 65536.0) > 185) retreat_until = 0;      // far enough to shoot it
    if (tic < retreat_until && retreat_from->type == MT_BARREL && retreat_from->health > 0) { dx = px - retreat_from->x / 65536.0; dy = py - retreat_from->y / 65536.0; d = hypot(dx, dy) + 0.01; v = 10; aim_mo = NULL; }
    double wx = d > 0.5 ? dx / d * v : 0, wy = d > 0.5 ? dy / d * v : 0;
    if (nocheat()) {
        double ad = aim_mo ? hypot((aim_mo->x - mo->x) / 65536.0, (aim_mo->y - mo->y) / 65536.0) : 9999;
        choose_weapon(tic, ad);
        if (aim_mo && v == 0 && ad > 1) {     // fight: strafe left and right across the line of fire, keep some distance
            static int side = 1; static long flip; double ux = (aim_mo->x - mo->x) / 65536.0 / ad, uy = (aim_mo->y - mo->y) / 65536.0 / ad;
            if (tic - flip > (long)(in_end_room() ? tp(23, "P_ENDDODGE", 18) : tp(17, "P_DODGE", 18))) { side = -side; flip = tic; }
            double back = ad < tp(18, "P_KEEP", 160) ? -8 : 0, sx = -uy * side * 10 + ux * back, sy = ux * side * 10 + uy * back;
            if (los_clear(px, py, px + sx * 3, py + sy * 3) && floor_clear(px, py, px + sx * 3, py + sy * 3)) { wx = sx; wy = sy; }
            else { side = -side; flip = tic; }
            double w = evade();
            if (w > 0) {      // look at the shots in the air: take the direction that stays clear of them
                double bx = wx, by = wy, bc = 1e18; static double ox, oy;
                for (int k = 0; k < 17; k++) {
                    double vx = k ? 14 * cos(k * M_PI / 8) : 0, vy = k ? 14 * sin(k * M_PI / 8) : 0;
                    if (k && !(los_clear(px, py, px + vx * 3, py + vy * 3) && floor_clear(px, py, px + vx * 3, py + vy * 3))) continue;
                    double c = shot_cost(vx, vy);
                    double nd = hypot(aim_mo->x / 65536.0 - px - vx * 10, aim_mo->y / 65536.0 - py - vy * 10), keep = tp(18, "P_KEEP", 160);
                    c = c * w - (vx * ox + vy * oy) / 40 - fabs(vx * -uy + vy * ux) / 14 * 3 + (nd < keep ? (keep - nd) / 10 : 0) + (nd > 900 ? 5 : 0);
                    if (k && !los_clear(px, py, px + vx * 9, py + vy * 9)) c += 3;
                    if (c < bc) { bc = c; bx = vx; by = vy; }
                }
                wx = ox = bx; wy = oy = by;
            }
        } else if (v > 4 && !timed_run && evade() > 0 && !in_end_room()) {      // on the way somewhere: leave the line of a shot that would hit
            double c0 = shot_cost(wx, wy);
            if (c0 > 4) {
                double bc = c0 * evade(), bx = wx, by = wy;
                for (int k = 0; k < 16; k++) {
                    double vx = 14 * cos(k * M_PI / 8), vy = 14 * sin(k * M_PI / 8);
                    if (!(los_clear(px, py, px + vx * 3, py + vy * 3) && floor_clear(px, py, px + vx * 3, py + vy * 3))) continue;
                    double c = shot_cost(vx, vy) * evade() + hypot(vx - wx, vy - wy) / 3; if (c < bc) { bc = c; bx = vx; by = vy; }
                }
                wx = bx; wy = by;
            }
        }
    }
    double a = (double)mo->angle * 2 * M_PI / 4294967296.0, ca = cos(a), sa = sin(a);
    if (!exit_ok && nteles && hypot(mx, my) > 1) { int q = tele_cross(px, py, px + mx * 7, py + my * 7); if (q >= 0 && (teles[q].dest == -1 || (teles[q].dest == -3 && crush_locked(teles[q].line)))) wx = wy = 0; }   // do not slide over an exit
    if (nocheat() && (wx != 0 || wy != 0)) {      // a crusher ahead: wait until it is up
        double wl = hypot(wx, wy); int here = (int)(mo->subsector->sector - sectors);
        if (!crusher_moving(here)) for (double q = 18; q <= 46; q += 7) {
            sector_t *cs = sector_at(px + wx / wl * q, py + wy / wl * q); if (!crusher_moving((int)(cs - sectors))) continue;
            ceiling_t *ct = cs->specialdata; int gap = FI(cs->ceilingheight - cs->floorheight), top = FI(ct->topheight - cs->floorheight), stopped = ct->direction == 0;
            if (stopped ? gap < 56 : ct->direction < 0 ? gap < 96 && gap < top - 4 : gap < 74 && gap < top - 6) { wx = wy = 0; crush_wait = tic; }
            break;
        }
    }
    if (nocheat() && nteles && tic - tele_go > 3 && hypot(mx, my) > 2) { int q = tele_cross(px, py, px + mx * 10, py + my * 10); if (q >= 0 && teles[q].dest >= 0) { wx *= 0.15; wy *= 0.15; } }      // nor into a teleporter
    int bf = 0, bs = 0; double be = 1e18;
    for (int f = -1; f <= 1; f++) for (int r = -1; r <= 1; r++) {   // r: +1 = strafe right
        double ax = f * 1.5625 * ca + r * 1.25 * sa, ay = f * 1.5625 * sa - r * 1.25 * ca;
        double e = hypot(mx + ax - wx, my + ay - wy) + 0.02 * (abs(f) + abs(r));
        if (e < be) { be = e; bf = f; bs = r; }
    }
    emit(tic, 1, KEY_RSHIFT);
    emit(tic, bf > 0, KEY_UPARROW); emit(tic, bf < 0, KEY_DOWNARROW);
    emit(tic, bs > 0, KEY_STRAFE_R); emit(tic, bs < 0, KEY_STRAFE_L);
    fwd_cnt += v > 1;
    double want; int fire = 0;
    if (aim_mo && !face_travel && !timed_run) {
        want = BAM2DEG(ang_to((aim_mo->x - mo->x) / 65536.0, (aim_mo->y - mo->y) / 65536.0) - mo->angle);
        if (is_d2()) fire = d2_fire(want);
        else if (fabs(want) < 12) { P_AimLineAttack(mo, mo->angle, 32 * 64 * FRACUNIT); fire = linetarget && ((linetarget->flags & MF_COUNTKILL) || linetarget->type == MT_SKULL || linetarget == aim_mo); }
    } else want = d > 12 ? BAM2DEG(ang_to(dx, dy) - mo->angle) : 0;
    turn_to(tic, want, 1);
    emit(tic, fire, KEY_FIRE);
}
static int rush;   // plan target is time critical (lift crossing): run straight
static void steer(long tic, double tx, double ty, int allow_run, int forward)
{
    if (fast_mode()) {
        mobj_t *m0 = players[consoleplayer].mo; int c0 = cell_of(FI(m0->x), FI(m0->y));
        drive(tic, tx, ty, !forward ? 0 : timed_run ? 17 : !allow_run ? 9 : ledge[c0] ? tp(12, "P_LEDGE", 7) : 16.5); return;
    }
    mobj_t *mo = players[consoleplayer].mo;
    double px = mo->x / 65536.0, py = mo->y / 65536.0;
    double err = BAM2DEG(ang_to(tx - px, ty - py) - mo->angle);
    int fastturn = ((forced_item >= 0 || rush) && fabs(err) > 50 && turn_held >= 6);
    double rate = turn_held < 6 ? 1.76 : (fastturn ? 7.03 : 3.52);
    int turn = 0;
    double db = rate * 0.75;
    if (forward && allow_run && turn_held == 0 && !nearw[cell_of((int)px, (int)py)] && !ledge[cell_of((int)px, (int)py)]) db = tp(0, "P_DB", 4.5);
    if ((forced_item >= 0 || rush) && forward) db = 10;
    if (err > db) turn = 1; else if (err < -db) turn = -1;
    int nw = nearw[cell_of((int)px, (int)py)] && forced_item < 0;
    if (fabs(err) > (rush ? tp(7, "P_RFWD", 75) : nw ? tp(1, "P_NW", 9) : tp(2, "P_FWD", 20))) { allow_run = 0; forward = 0; }
    if ((nw || ledge[cell_of((int)px, (int)py)]) && forced_item < 0) allow_run = 0;
    // momentum brake: running momentum carries ~10 ticks of travel; if that would take us off a ledge we do not
    // intend to drop from, stop pushing and push back instead
    int brake = 0;
    if (!(path_tx_flr < FI(mo->z) - 24)) {
        double mx = mo->momx / 65536.0, my = mo->momy / 65536.0;
        if (hypot(mx, my) > tp(5, "P_BM", 5)) {
            for (int k = 1; k <= 4 && !brake; k++) {
                double qx = px + mx * 2.7 * k, qy = py + my * 2.7 * k;   // total travel ~10.7 * mom
                if (FI(sector_at(qx, qy)->floorheight) < FI(mo->floorz) - tp(6, "P_BD", 40)) brake = 1;
            }
        }
    }
    if (brake) { forward = 0; allow_run = 0; }
    emit(tic, brake, KEY_DOWNARROW);
    emit(tic, turn > 0, KEY_LEFTARROW); emit(tic, turn < 0, KEY_RIGHTARROW);
    turn_held = turn ? turn_held + 1 : 0;
    fwd_cnt += forward;
    emit(tic, forward, KEY_UPARROW);
    emit(tic, (forward && allow_run && fabs(err) < ((forced_item >= 0 || rush) ? 20 : tp(3, "P_RUN", 9)) && (!turn || (forced_item >= 0 || rush) || (tp(4, "P_RT", 0) > 0 && turn_held <= tp(4, "P_RT", 0)))) || (fastturn && turn), KEY_RSHIFT);
}

static int floor_clear(double ax, double ay, double bx, double by)
{
    double d = hypot(bx - ax, by - ay); int n = (int)(d / 6) + 1; int pf = FI(sector_at(ax, ay)->floorheight);
    for (int i = 1; i <= n; i++) {
        double t = (double)i / n; sector_t *sc = sector_at(ax + (bx - ax) * t, ay + (by - ay) * t); int f = FI(sc->floorheight);
        if (abs(f - pf) > 24 && !lift_s[sc - sectors]) return 0;
        pf = f;
    }
    return 1;
}
static int path_next(int from, int goal, double *tx, double *ty, int *steps)
{
    // walk back from goal to the cell adjacent to `from`; build list
    static int pth[20000]; int n = 0;
    for (int c = goal; c != -1 && n < 20000; c = par[c]) pth[n++] = c;
    if (n < 2) return 0;
    // pth[n-1] == from. choose farthest node within ~90 units with clear LOS
    mobj_t *mo = players[consoleplayer].mo;
    double px = mo->x / 65536.0, py = mo->y / 65536.0;
    // nearest path node to the player (the tree is rooted at the plan-time start cell)
    int j = n - 1; double bd = 1e18;
    for (int i = n - 1; i >= 0 && i > n - 400; i--) {
        double qx = gx0 + (pth[i] % gw) * CS, qy = gy0 + (pth[i] / gw) * CS; double d = hypot(qx - px, qy - py);
        if (is_d2() && flr[pth[i]] - FI(mo->z) > 24) continue;      // a ledge above the player is not where it is on the path, however near on the map
        if (d < bd - 1) { bd = d; j = i; }
    }
    if (j == 0) return 0;
    if (fast_mode() && nteles) {
        int po = -1; for (int i = j; i > 0 && i > j - 48; i--) if (tvia[pth[i - 1]] >= 0 && par[pth[i - 1]] == pth[i]) { po = i; break; }   // pth[po] -> teleporter
        if (po >= 0 && hypot(gx0 + (pth[po] % gw) * CS - px, gy0 + (pth[po] / gw) * CS - py) < (po == j ? 60 : 14)) {
            int v = tvia[pth[po - 1]]; double cx = gx0 + (pth[po] % gw) * CS, cy = gy0 + (pth[po] / gw) * CS, vx = gx0 + (v % gw) * CS - cx, vy = gy0 + (v / gw) * CS - cy, l = hypot(vx, vy);
            tele_go = cur_tic; *tx = cx + vx / l * 48; *ty = cy + vy / l * 48; *steps = n; lift_ahead = -1; path_tx_flr = flr[pth[po]]; dbg_tx = *tx; dbg_ty = *ty; dbg_j = j; return 1;
        }
    }
    int pick = j - 1;
    for (int i = j - 1; i >= 0 && i > j - (rush || fast_mode() ? 48 : 16); i--) {
        double qx = gx0 + (pth[i] % gw) * CS, qy = gy0 + (pth[i] / gw) * CS;
        if (fast_mode() && nteles && tvia[pth[i]] >= 0 && par[pth[i]] == pth[i + 1]) break;
        if (hypot(qx - px, qy - py) > (rush || fast_mode() ? tp(8, "P_RLOOK", 260) : 100)) break;
        if (is_d2() && flr[pth[i]] - FI(mo->z) > 24) break;      // never aim past a climb of more than a step: the way up to it is not straight
        if (los_clear(px, py, qx, qy) && floor_clear(px, py, qx, qy)) pick = i;
    }
    for (int i = pick; i >= 0; i--) {   // never aim at a target closer than 28 units: heading flips wildly
        double qx = gx0 + (pth[i] % gw) * CS, qy = gy0 + (pth[i] / gw) * CS;
        if (fast_mode() && nteles && i < pick && tvia[pth[i]] >= 0 && par[pth[i]] == pth[i + 1]) break;
        if (is_d2() && i < j - 1 && flr[pth[i]] - FI(mo->z) > 24) break;
        pick = i;
        if (hypot(qx - px, qy - py) >= 28) break;
    }
    lift_ahead = -1;
    for (int i = j - 1; i >= 0 && i > j - 20; i--) {
        int c = pth[i];
        if (doorc[c] & 2) for (int k = 0; k < 5; k++) { int sc = samp[c * 5 + k]; if (lift_s[sc]) { lift_ahead = sc; lift_ahead_d = hypot(gx0 + (c % gw) * CS - px, gy0 + (c / gw) * CS - py); break; } }
        if (lift_ahead >= 0) break;
    }
    path_tx_flr = flr[pth[j > 3 ? j - 3 : 0]];
    *tx = gx0 + (pth[pick] % gw) * CS; *ty = gy0 + (pth[pick] / gw) * CS; *steps = n; dbg_tx = *tx; dbg_ty = *ty; dbg_j = j;
    return 1;
}

// DG_BOT_PLAN=<file>: line numbers (whitespace separated) in the order tools/sectorgraph.py says they must be
// triggered. They are taken before items, but only when reachable without dropping down (so the bot never
// jumps into a pit before the line that raises it was fired).
// scripted manoeuvres (plan token S@x,y;op;op;...): walk to x,y by path finding, then execute the ops without it
//   gX,Y drive there   rX,Y run there at full speed   hX,Y run and jump onto the pillar at X,Y   uN use line N
//   pX,Y push towards X,Y for 30 tics (item behind a blocking line)
//   kX,Y stay at X,Y and shoot until no monster is in sight
//   uN,1 use line N and go on in the same moment
//   lN wait until the lift behind line N is down
//   w wait until the floor under us stops moving   fN / eN wait until our floor is >= N / <= N   zN wait N tics
typedef struct { char op; int a, b; } op_t;
static struct { int x, y, n, done, tries, late, left; op_t op[40]; } steps[32]; static int nsteps, scur = -1, sop, spre; static long sop_tic;
static void parse_step(const char *t)
{
    if (nsteps >= 24) return;
    int off = 0; steps[nsteps].late = t[1] == '+'; steps[nsteps].left = 9999;
    if (t[1] == '=') { char *e; steps[nsteps].late = 1; steps[nsteps].left = strtol(t + 2, &e, 10); t = e - 1; }      // S=N@x,y: late, and no more than N monsters are left
    if (sscanf(t, "%*c%*[@+]%d,%d%n", &steps[nsteps].x, &steps[nsteps].y, &off) < 2) return;
    for (t += off; *t == ';' && steps[nsteps].n < 40;) {
        op_t o = {t[1], 0, 0}; t += 2; if (*t == '-' || (*t >= '0' && *t <= '9')) { o.a = strtol(t, (char **)&t, 10); if (*t == ',') o.b = strtol(t + 1, (char **)&t, 10); }
        steps[nsteps].op[steps[nsteps].n++] = o;
    }
    nsteps++;
}
static struct { int trig, line, x, y, tx, ty, state, tries, done; } timed[8]; static int ntimed, tcur = -1;
static int timed_for(int line) { for (int i = 0; i < ntimed; i++) if (timed[i].line == line) return i; return -1; }
static int plan_lines[256], plan_rush[256], nplan, plan_loaded;
// plan tokens Ri<x>,<y> (item there), Rl<line>, Rk<number of the S token>: stops of a hand-made route, in this order
// X<line>: never go for this line, a scripted step crosses it
// Rx<x>,<y>: this item cannot be reached in a single player game, do not count it
static int rehearse_line = -1; static unsigned char rehearsed[8192];
static int have_key_for(int sp)
{
    player_t *p = &players[consoleplayer];
    switch (sp) { case 26: case 32: case 99: case 133: return p->cards[0] || p->cards[3];
                  case 27: case 34: case 136: case 137: return p->cards[1] || p->cards[4];
                  case 28: case 33: case 134: case 135: return p->cards[2] || p->cards[5]; }
    return 1;
}
static int plan_pick(int start, int allow_chain)
{
    if (!plan_loaded) { plan_loaded = 1; const char *f = getenv("DG_BOT_PLAN"); FILE *fp = f ? fopen(f, "r") : NULL;
        if (fp) { char tok[600]; while (nplan < 256 && fscanf(fp, "%599s", tok) == 1) {
            if (tok[0] == 'S') { parse_step(tok); continue; }
            if (tok[0] == 'X') { int l = atoi(tok + 1); if (l >= 0 && l < 8192) line_tried[l] = 1; continue; }
            if (tok[0] == 'Y') { int l = atoi(tok + 1); if (l >= 0 && l < 8192) { line_tried[l] = 1; plan_excl[l] = 1; } continue; }
            if (tok[0] == 'R' && nroute < 400) { route[nroute].kind = tok[1]; route[nroute].b = 0; if (sscanf(tok + 2, "%d,%d", &route[nroute].a, &route[nroute].b) < 1) continue;
                if (tok[1] != 'x') { nroute++; continue; }
                for (int i = 0; i < nitems; i++) if (abs(items[i].x - route[nroute].a) < 8 && abs(items[i].y - route[nroute].b) < 8) items[i].extra = 1;
                continue; }
            if (tok[0] == 'T' && ntimed < 8) { if (sscanf(tok, "T%d:%d:%d,%d:%d,%d", &timed[ntimed].trig, &timed[ntimed].line, &timed[ntimed].x, &timed[ntimed].y, &timed[ntimed].tx, &timed[ntimed].ty) == 6) ntimed++; continue; } plan_rush[nplan] = tok[0] == '!'; plan_lines[nplan++] = atoi(tok + (tok[0] == '!')); } fclose(fp); } }
    rush = 0;
    if (!nplan || forced_item >= 0 || forced_line >= 0) return 0;
    pass_mode = 1; allow_drop = 0; dijkstra(start);
    for (int k = 0; k < nplan; k++) {
        int li = plan_lines[k]; if (li >= numlines || li >= 8192) continue;
        line_t *l = &lines[li];
        if (!allow_chain) {   // timed lift crossings (lift trigger followed by rushed lines) only when nothing else is left
            if (plan_rush[k] && k > 0 && !(line_tried[plan_lines[k - 1]] || lines[plan_lines[k - 1]].special == 0)) continue;
            if (lift_spec(l->special) && k + 1 < nplan && plan_rush[k + 1]) continue;
        }
        if (line_tried[li] || l->special == 0 || (lift_spec(l->special) && !getenv("DG_BOT_PLANLIFT")) || !have_key_for(l->special)) continue;
        if (allow_chain && lift_spec(l->special) && k + 1 < nplan && plan_rush[k + 1]) {
            int j = k + 1; while (j + 1 < nplan && plan_rush[j + 1]) j++;
            int rl = plan_lines[j];
            if (rl < 8192 && !rehearsed[rl]) {   // walk the timed route once first so that monsters on it are dead
                double rx, ry; int rc = stand_cell_for_line(&lines[rl], &rx, &ry);
                if (rc >= 0 && dist[rc] < (1 << 30)) {
                    goal_kind = G_WALK; walking = 0; goal_idx = rl; goal_cell = rc; goal_fx = rx; goal_fy = ry; rehearse_line = rl; rush = 0;
                    if (botlog) fprintf(botlog, "# rehearse line %d before lift line %d\n", rl, li);
                    return 1;
                }
            }
        }
        double fx, fy; int c = stand_cell_for_line(l, &fx, &fy);
        if (botlog && cur_tic % 500 < 5) fprintf(botlog, "# plan %ld line %d spec %d stand=%d dist=%d\n", cur_tic, li, l->special, c, c >= 0 ? dist[c] : -1);
        if (c < 0 || dist[c] >= (1 << 30)) continue;
        if (!allow_chain && fast_mode() && dist[c] >= TELE_COST) continue;
        goal_kind = (use_spec(l->special) || manual_door(l->special)) ? G_USE : G_WALK; walking = 0; goal_idx = li; goal_cell = c; goal_fx = fx; goal_fy = fy; rush = plan_rush[k];
        return 1;
    }
    return 0;
}
// is the line being walked a plan line directly followed by a rushed (timed) line?
static int plan_rush_next(void)
{
    for (int k = 0; k + 1 < nplan; k++) if (plan_lines[k] == goal_idx && plan_rush[k + 1]) return 1;
    return 0;
}
// is there anything to fetch at x,y? (nocheat: jumps for nothing are skipped)
static int wanted_at(int x, int y)
{
    for (int i = 0; i < nitems; i++) if (!items[i].done && abs(items[i].x - x) < 40 && abs(items[i].y - y) < 40 && item_exists(i) && item_wanted(i)) return 1;
    return 0;
}
static int step_useless(int i)
{
    int jumps = 0, want = 0; if (!nocheat()) return 0;
    for (int k = 0; k < steps[i].n; k++) if (steps[i].op[k].op == 'h') {      // a jump counts when an item is wanted at its landing or on the way after it
        jumps++; for (int q = k; q < steps[i].n && !want; q++) if (strchr("ghr", steps[i].op[q].op)) want = wanted_at(steps[i].op[q].a, steps[i].op[q].b); }
    return jumps && !want;
}
static int exit_dead;       // everything is done, but the exit cannot be reached by walking
static int step_pick(int start, int late)
{
    if (!plan_loaded) plan_pick(start, 0);
    { static long full; if (nroute && players[consoleplayer].itemcount >= totalitems && players[consoleplayer].killcount >= totalkills) { if (!full) full = cur_tic; if (cur_tic - full < 1400 && !exit_dead) return 0; } else full = 0; }      // everything done: to the exit, a step that was left out (a bridge that fell) is not needed
    int pend = 0; for (int i = 0; i < nsteps; i++) pend += !steps[i].done && (late || !steps[i].late);
    if (!pend) return 0;
    int alive = 0; for (int i = 0; i < nmons; i++) alive += mon_alive(mons[i].mo);
    for (int drop = 0; drop < 2; drop++) {      // the start of a special route may lie below a ledge
        pass_mode = 1; allow_drop = drop; dijkstra(start);
        for (int i = 0; i < nsteps; i++) {
            if (steps[i].done || (steps[i].late && !late) || alive > steps[i].left || step_useless(i)) continue;
            int c = best_cell_near(steps[i].x, steps[i].y, 16); if (c < 0) continue;
            // not through a teleporter while this area is not finished (once all items and kills are in, the teleporter is allowed)
            if (!late && dist[c] >= TELE_COST && !(players[consoleplayer].itemcount >= totalitems && players[consoleplayer].killcount >= totalkills)) continue;
            goal_kind = G_STEP; goal_idx = i; goal_cell = c; goal_fx = steps[i].x; goal_fy = steps[i].y; return 1;
        }
    }
    allow_drop = 0;
    return 0;
}
// stuck in a pit of poison with a lift whose switch is its own side (line 62 or 123): the manoeuvre that calls it and rides out
// the lift a switch line works: its back sector, or for a one-sided switch the sector with the line's tag
static sector_t *lift_sector_for(line_t *l)
{
    if (l->backsector) return l->backsector;
    for (int i = 0; i < numsectors; i++) if (sectors[i].tag == l->tag && &sectors[i] != l->frontsector) return &sectors[i];
    return NULL;
}
static int lift_out(void)
{
    mobj_t *mo = players[consoleplayer].mo; double px = FI(mo->x), py = FI(mo->y), best = 400; int b = -1, slot = 31;
    for (int i = 0; i < numlines; i++) {
        line_t *l = &lines[i]; if (l->special != 62 && l->special != 123) continue;
        if (plan_excl[i]) continue;
        if (l->backsector ? (l->frontsector != mo->subsector->sector || l->backsector->tag != l->tag)
                          : (!hurt_floor(l->frontsector) || !hurt_floor(mo->subsector->sector) || !lift_sector_for(l))) continue;      // one-sided: a switch in the pit lowers the lift with its tag
        double mx = (FI(l->v1->x) + FI(l->v2->x)) / 2.0, my = (FI(l->v1->y) + FI(l->v2->y)) / 2.0, q = hypot(mx - px, my - py); if (q < best) { best = q; b = i; }
    }
    if (b < 0) return 0;
    line_t *l = &lines[b]; double ax = FI(l->v1->x), ay = FI(l->v1->y), dx = FI(l->v2->x) - ax, dy = FI(l->v2->y) - ay, len = hypot(dx, dy), nx = dy / len, ny = -dx / len, mx = ax + dx / 2, my = ay + dy / 2;
    memset(&steps[slot], 0, sizeof steps[slot]); steps[slot].x = mx + nx * 32; steps[slot].y = my + ny * 32;
    op_t o[] = {{'g', (int)(mx + nx * 32), (int)(my + ny * 32)}, {'u', b, 0}, {'l', b, 0}, {'w', 0, 0}};
    steps[slot].n = 4; memcpy(steps[slot].op, o, sizeof o); scur = slot; sop = 0; spre = 0; sop_tic = cur_tic; return 1;
}
// executes the current manoeuvre; returns 0 when it is over
static int step_run(long tic)
{
    mobj_t *mo = players[consoleplayer].mo; double px = mo->x / 65536.0, py = mo->y / 65536.0, sp = hypot(mo->momx / 65536.0, mo->momy / 65536.0);
    if (sop >= steps[scur].n) { steps[scur].done = 1; if (botlog) fprintf(botlog, "# %ld step %d done at %.0f %.0f z=%d\n", tic, scur, px, py, FI(mo->z)); return 0; }
    op_t o = steps[scur].op[sop]; double d = hypot(o.a - px, o.b - py); int next = 0; long t = tic - sop_tic;
    static double lx, ly;   // launch point of a jump
    static long use_up; if (use_up && tic >= use_up) { emit(tic, 0, KEY_USE); use_up = 0; }
    aim_mo = NULL; aim_hold = 0; timed_run = 0; face_travel = 0;
    switch (o.op) {
    case 'g': drive(tic, o.a, o.b, 12); next = d < 10 && sp < 4; break;
    case 'r': timed_run = 1; drive(tic, o.a, o.b, 17); timed_run = 0; next = d < 26; break;
    case 'j': {     // running jump, j<A*100+N>,<B>: fastest possible run (forward + strafe left, 39 degrees off the facing), direction A for N tics, then B
        static int run_t; if (t == 0) run_t = 0;
        double dir = (run_t < o.a % 100 ? o.a / 100 : o.b) - BAM2DEG((int)mo->angle) - 38.66; while (dir > 180) dir -= 360; while (dir < -180) dir += 360;
        static int was_air; int air = mo->z > mo->floorz; if (t == 0) was_air = 0; was_air |= air && spre;
        if (!spre) { emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_DOWNARROW); emit(tic, 0, KEY_STRAFE_L); emit(tic, 0, KEY_STRAFE_R); emit(tic, 0, KEY_RSHIFT); emit(tic, 0, KEY_FIRE); turn_to(tic, dir, 0); if (fabs(dir) < 2 && sp < 0.5) spre = 1; break; }
        run_t++;
        emit(tic, 0, KEY_DOWNARROW); emit(tic, 0, KEY_STRAFE_R); emit(tic, 1, KEY_RSHIFT); emit(tic, 1, KEY_UPARROW); emit(tic, 1, KEY_STRAFE_L); emit(tic, 0, KEY_FIRE);
        if (!air) turn_to(tic, dir, 1);
        next = (was_air && !air) || t > 120; if (next) release_all(tic);
        break; }
    case 'p': drive(tic, o.a, o.b, 6); next = t > 30; break;
    case 'a': {      // shoot the barrel at x,y from here
        mobj_t *bb = NULL; double bd = 48; find_barrels();
        for (int i = 0; i < nbarrels; i++) { double q = hypot(FI(barrels[i]->x) - o.a, FI(barrels[i]->y) - o.b); if (barrels[i]->health > 0 && q < bd) { bd = q; bb = barrels[i]; } }
        if (bb && t < 350) { aim_mo = bb; aim_hold = 1; } else next = 1;
        drive(tic, px, py, 0); break; }
    case 'i': {      // shoot at the line from here with bullets or shells, until its special is used up or its sector moves (or 150 tics)
        line_t *l = &lines[o.a]; double mx = (FI(l->v1->x) + FI(l->v2->x)) / 2.0, my = (FI(l->v1->y) + FI(l->v2->y)) / 2.0, e = BAM2DEG(ang_to(mx - px, my - py) - mo->angle);
        int moves = 0; for (int i = 0; i < numsectors; i++) if (l->tag && sectors[i].tag == l->tag && sectors[i].specialdata) moves = 1;
        emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_DOWNARROW); emit(tic, 0, KEY_STRAFE_L); emit(tic, 0, KEY_STRAFE_R);
        turn_to(tic, e, 0);
        next = moves || t > 150; emit(tic, !next && bullet_weapon(tic) && fabs(e) < 2, KEY_FIRE);
        break; }
    case 'k': if (t == 0) for (int i = 0; i < nmons; i++) if (hypot(FI(mons[i].mo->x) - px, FI(mons[i].mo->y) - py) < 400) mons[i].aim_skip = 0;
        aim_update(tic); drive(tic, o.b ? o.a : px, o.b ? o.b : py, 4); next = (t > 40 && !aim_mo) || t > 400; break;
    case 'w': drive(tic, px, py, 0); next = t > 12 && !mo->subsector->sector->specialdata; break;
    case 'z': drive(tic, px, py, 0); next = t >= o.a; break;
    case 'F': {     // fire one rocket when the feet are at z or higher (z<=376): no movement, aimed at the opening in front of the Boss Brain, rocket launcher
        static int rfired, rammo, ract; static long rfire_t;
        player_t *pl = &players[consoleplayer];
        if (!ract) { ract = 1; rfired = 0; rammo = pl->ammo[am_misl]; rfire_t = 0; }
        double e = atan2(1700.0 - mo->y / 65536.0, 2880.0 - mo->x / 65536.0) * 57.29578 - BAM2DEG((int)mo->angle); while (e > 180) e -= 360; while (e < -180) e += 360;
        emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_DOWNARROW); emit(tic, 0, KEY_STRAFE_L); emit(tic, 0, KEY_STRAFE_R);
        turn_to(tic, e, 0);
        int rdy = pl->readyweapon == wp_missile && pl->pendingweapon == wp_nochange;
        if (!rdy && pl->weaponowned[wp_missile] && !weapon_down && pl->pendingweapon == wp_nochange) { weapon_tic = tic; weapon_down = '5'; emit(tic, 1, '5'); }
        if (weapon_down && tic >= weapon_tic + 3) { emit(tic, 0, weapon_down); weapon_down = 0; }
        if (!rfired && rdy && fabs(e) < 1.1 && FI(mo->z) >= o.a && FI(mo->z) <= 376) { rfired = 1; rfire_t = tic; rammo = pl->ammo[am_misl]; }
        if (rfired && pl->ammo[am_misl] < rammo) { emit(tic, 0, KEY_FIRE); next = 1; if (botlog) fprintf(botlog, "# %ld rocket op F%d fired at z=%d, %ld tics after the key, brain hp %d\n", tic, o.a, FI(mo->z), tic - rfire_t, brain_hp()); }
        else if (!rfired && FI(mo->z) > 376) { emit(tic, 0, KEY_FIRE); next = 1; if (botlog) fprintf(botlog, "# %ld rocket op F%d missed: z=%d above 376, brain hp %d\n", tic, o.a, FI(mo->z), brain_hp()); }
        else if (t > 700) { emit(tic, 0, KEY_FIRE); next = 1; if (botlog) fprintf(botlog, "# %ld rocket op F%d timed out\n", tic, o.a); }
        else emit(tic, rfired, KEY_FIRE);
        if (next) ract = 0;
        break; }
    case 'f': drive(tic, px, py, 0); next = FI(mo->floorz) >= o.a; break;
    case 'e': drive(tic, px, py, 0); next = FI(mo->floorz) <= o.a; break;
    case 'l': { sector_t *ls = lift_sector_for(&lines[o.a]); drive(tic, px, py, 0); next = !ls || FI(ls->floorheight) <= FI(mo->floorz) + 24 || t > 90; break; }
    case 'u': { line_t *l = &lines[o.a]; double mx = (FI(l->v1->x) + FI(l->v2->x)) / 2.0, my = (FI(l->v1->y) + FI(l->v2->y)) / 2.0;
        double e = BAM2DEG(ang_to(mx - px, my - py) - mo->angle);
        emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_DOWNARROW); emit(tic, 0, KEY_STRAFE_L); emit(tic, 0, KEY_STRAFE_R); emit(tic, 0, KEY_FIRE);
        if (!held[KEY_USE]) turn_to(tic, e, 1);
        if (fabs(e) < 6 && !spre) { emit(tic, 1, KEY_USE); spre = 1; if (o.b) { use_up = tic + 2; next = 1; } } else if (spre && ++spre > 4) { emit(tic, 0, KEY_USE); next = 1; }
        break; }
    case 'h':
        if (spre == 0) { double k = 26 / (d + 1e-6); lx = px - (o.a - px) * k; ly = py - (o.b - py) * k; spre = 1; }
        if (spre == 1) { drive(tic, lx, ly, 5); if (hypot(lx - px, ly - py) < 7 && sp < 1.5) spre = 2; }
        else if (spre == 2) { timed_run = 1; drive(tic, o.a, o.b, 17); timed_run = 0; if (d < 38) spre = 3; }
        else { drive(tic, o.a, o.b, 8); next = d < 9 && sp < 1.5 && mo->z == mo->floorz; }
        break;
    }
    { static double jx, jy; if (sop > 0 && hypot(px - jx, py - jy) > 60) sop = steps[scur].n - 1, next = 1; jx = px; jy = py; }      // teleported: the manoeuvre is over
    if (o.op == 'h' && spre == 3 && nocheat() && mo->z == mo->floorz && FI(mo->z) < FI(sector_at(o.a, o.b)->floorheight) - 24) { if (++steps[scur].tries >= 6) steps[scur].done = 1; if (botlog) fprintf(botlog, "# %ld jump missed op %d\n", tic, sop); return 0; }
    if (next) { sop++; sop_tic = tic; spre = 0; }
    else if (t > 500) { if (++steps[scur].tries >= 6) steps[scur].done = 1; if (botlog) fprintf(botlog, "# %ld step %d FAILED at op %d (%c) pos %.0f %.0f z=%d\n", tic, scur, sop, o.op, px, py, FI(mo->z)); return 0; }
    else if (o.op == 'h' && spre == 3 && mo->z == mo->floorz && d > 60) { if (++steps[scur].tries >= 6) steps[scur].done = 1; if (botlog) fprintf(botlog, "# %ld jump missed op %d pos %.0f %.0f z=%d\n", tic, sop, px, py, FI(mo->z)); return 0; }
    return 1;
}
// timed crossing: run from a staging point over the lift trigger line onto the lift while it is down
static int timed_pick(int start)
{
    timed_run = 0;
    if (tcur < 0) for (int i = 0; i < ntimed; i++) if (!timed[i].done && timed[i].tries < 6) { tcur = i; timed[i].state = 0; break; }
    if (tcur < 0) return 0;
    pass_mode = 1; allow_drop = 0; dijkstra(start);
    if (timed[tcur].state == 0) {
        int c = best_cell_near(timed[tcur].x, timed[tcur].y, 24);
        if (c < 0) { tcur = -1; return 0; }
        goal_kind = G_STAGE; goal_idx = tcur; goal_cell = c; goal_fx = timed[tcur].x; goal_fy = timed[tcur].y; return 1;
    }
    allow_drop = 1; dijkstra(start);
    line_t *l = &lines[timed[tcur].line]; sector_t *pad = lift_s[l->backsector - sectors] ? l->backsector : l->frontsector;
    double cx = timed[tcur].tx, cy = timed[tcur].ty; int c = best_cell_near(cx, cy, 24);
    if (c < 0) { cx = FI(pad->soundorg.x); cy = FI(pad->soundorg.y); c = best_cell_near(cx, cy, 24); }   // door behind the lift still closed
    if (c < 0) return 0;
    timed_run = 1; goal_kind = G_TIMED; goal_idx = tcur; goal_cell = c; goal_fx = cx; goal_fy = cy; return 1;
}
// monsters: walk up to the nearest one; if it cannot be reached, go where it can be seen
static int cell_sees(int c, mobj_t *m)
{
    static mobj_t eye; eye = *players[consoleplayer].mo;
    eye.x = (gx0 + (c % gw) * CS) << 16; eye.y = (gy0 + (c / gw) * CS) << 16; eye.z = flr[c] << 16; eye.subsector = R_PointInSubsector(eye.x, eye.y);
    return P_CheckSight(&eye, m);
}
// the nearest reachable cell within r of the monster that has a clear view of it (not one behind the wall beside it)
static int cell_facing(mobj_t *m, int r)
{
    int x = FI(m->x), y = FI(m->y), best = -1, bd = 1 << 30;
    for (int cy = (int)((y - r - gy0) / CS); cy <= (int)((y + r - gy0) / CS); cy++) for (int cx = (int)((x - r - gx0) / CS); cx <= (int)((x + r - gx0) / CS); cx++) {
        if (cx < 0 || cy < 0 || cx >= gw || cy >= gh) continue;
        int c = IDX(cx, cy); if (okc[c] && dist[c] < bd && hypot(gx0 + cx * CS - x, gy0 + cy * CS - y) <= r && cell_sees(c, m)) { bd = dist[c]; best = c; }
    }
    return best;
}
// E2M8, E3M8: the level ends when the boss dies, so everything else comes first
static int boss_later(mobj_t *m)
{
    if (!nocheat() || gamemap != 8 || gameepisode == 1 || m->info->spawnhealth < 3000 || tp(33, "P_BOSSNOW", 0) > 0) return 0;
    for (int i = 0; i < nitems; i++) if (!items[i].done && !tried[i] && !items[i].extra && item_wanted(i)) return 1;
    for (int i = 0; i < nmons; i++) if (mons[i].mo != m && mon_alive(mons[i].mo) && mons[i].fails <= 4) return 1;
    return 0;
}
static int route_bias(int x, int y);
// a monster or item standing in poison is not chased: the way back out is usually a lift the bot does not know (MAP09 NW pit)
static int in_poison_at(double x, double y) { return nocheat() && hurt_floor(sector_at((int)x, (int)y)); }
static int nearest_reachable_kill(int *cost)
{
    int bi = -1, bc = -1, bd = 1 << 30;
    for (int i = 0; i < nmons; i++) {
        mobj_t *m = mons[i].mo; if (!mon_alive(m) || cur_tic < mons[i].skip_until || mons[i].fails > 4 || boss_later(m) || in_poison_at(FI(m->x), FI(m->y))) continue;
        int c = best_cell_near(FI(m->x), FI(m->y), 56);
        if (c < 0 || dist[c] >= (1 << 30)) continue;
        int dc = dist[c] + route_bias(FI(m->x), FI(m->y)); if (dc < 1) dc = 1 + dist[c] / 50;
        if (dc < bd && cell_sees(c, m)) { bd = dc; bi = i; bc = c; }
    }
    if (bi < 0) return 0;
    *cost = bd; goal_kind = G_KILL; goal_idx = bi; goal_cell = bc; goal_fx = FI(mons[bi].mo->x); goal_fy = FI(mons[bi].mo->y); return 1;
}
// the first stop of the route that can be reached; what is close by (P_NEARI items, P_NEARK monsters) comes first
static int (*trail)[2]; static int ntrail;      // where the player has been in this level
// can the stop r still be a goal at all, wherever it is? (no path search needed to say no)
static int stop_open(int r)
{
    int a = route[r].a, b = route[r].b;
    if (route[r].kind == 'i') { for (int i = 0; i < nitems; i++) if (!items[i].done && !items[i].extra && !tried[i] && abs(items[i].x - a) < 8 && abs(items[i].y - b) < 8) return 1; return 0; }
    if (route[r].kind == 'l' && timed_for(a) >= 0) return !timed[timed_for(a)].done;
    if (route[r].kind == 'l') return a < numlines && a < 8192 && !line_tried[a] && lines[a].special;
    if (route[r].kind == 'k') return a < nsteps && !steps[a].done;
    if (route[r].kind == 'm') { for (int i = 0; i < nmons; i++) if (mon_alive(mons[i].mo) && mons[i].mo->spawnpoint.x == a && mons[i].mo->spawnpoint.y == b) return 1; return 0; }
    return 1;
}
static int route_pick(int start)
{
    static long rskip[400]; static int cur = -1, near; static long since;
    static unsigned char late[400]; static int seen;       // the player stood on this item and could not take it (armour full): no way back across the map for it, the end is soon enough
    if (ntrail < seen) { seen = 0; memset(late, 0, sizeof late); }
    for (; seen < ntrail; seen++) for (int r = 0; r < nroute; r++) if (route[r].kind == 'i' && abs(trail[seen][0] - route[r].a) < 26 && abs(trail[seen][1] - route[r].b) < 26) late[r] = 1;
    if (!plan_loaded) plan_pick(start, 0);
    if (!nroute || forced_item >= 0 || forced_line >= 0) return 0;
    int kind = 0, idx = 0, cell = -1, drop = 0, best = nroute; double fx = 0, fy = 0;
    for (int lt = 0; lt < 2 && cell < 0; lt++)
    for (int dr = 0; dr < 2 && best > 0; dr++) {        // the earlier stop counts, even when it takes a drop
        int open = 0; for (int r = 0; r < best && !open; r++) open = cur_tic >= rskip[r] && late[r] == lt && stop_open(r);
        if (!open) continue;
        pass_mode = 1; allow_drop = dr; dijkstra(start);
        for (int r = 0; r < best; r++) {
            if (cur_tic < rskip[r] || late[r] != lt) continue;
            int was = cell; cell = -1; int a = route[r].a, b = route[r].b;
            if (route[r].kind == 'i') {
                for (int i = 0; i < nitems; i++) if (!items[i].done && !items[i].extra && !tried[i] && abs(items[i].x - a) < 8 && abs(items[i].y - b) < 8 && (item_wanted(i) || (is_d2() && !touched[i]))) { int c = best_cell_item(items[i].x, items[i].y, items[i].z); if (c >= 0 && dist[c] < (1 << 30)) { kind = G_ITEM; idx = i; cell = c; fx = items[i].x; fy = items[i].y; } }
            } else if (route[r].kind == 'l' && timed_for(a) >= 0) {      // a lift that is only down for a moment: the run over its trigger line
                int t = timed_for(a), c; if (timed[t].done || timed[t].tries >= 6) { cell = was; continue; }
                c = best_cell_near(timed[t].x, timed[t].y, 24); if (c >= 0 && dist[c] < (1 << 30)) { kind = G_STAGE; idx = t; cell = c; fx = timed[t].x; fy = timed[t].y; }
            } else if (route[r].kind == 'l' && a < numlines && a < 8192 && !line_tried[a] && lines[a].special && have_key_for(lines[a].special)) {
                double x, y; int c = stand_cell_for_line(&lines[a], &x, &y); if (c >= 0 && dist[c] < (1 << 30)) { kind = use_spec(lines[a].special) || manual_door(lines[a].special) ? G_USE : G_WALK; idx = a; cell = c; fx = x; fy = y; }
            } else if (route[r].kind == 'm' && kill_mode()) {
                for (int i = 0; i < nmons && cell < 0; i++) { mobj_t *m = mons[i].mo; if (!mon_alive(m) || m->spawnpoint.x != a || m->spawnpoint.y != b || cur_tic < mons[i].skip_until || mons[i].fails > 4 || boss_later(m)) continue;
                    int c = cell_facing(m, 56); if (c >= 0 && dist[c] < (1 << 30)) { kind = G_KILL; idx = i; cell = c; fx = FI(m->x); fy = FI(m->y); } }
            } else if (route[r].kind == 'k' && a < nsteps && !steps[a].done) { int c = best_cell_near(steps[a].x, steps[a].y, 16); if (c >= 0 && dist[c] < (1 << 30)) { kind = G_STEP; idx = a; cell = c; fx = steps[a].x; fy = steps[a].y; } }
            if (cell >= 0) { best = r; drop = dr; } else cell = was;
        }
    }
    if (cell < 0) { allow_drop = 0; return nocheat() && (players[consoleplayer].itemcount < totalitems || players[consoleplayer].killcount < totalkills) && restart_plats() ? route_pick(start) : 0; }
    allow_drop = drop; dijkstra(start);      // 5 s without getting closer to the stop: the next ones first
    static long last; if (aim_mo && cur_tic - last < 200) since += cur_tic - last;      // time spent fighting does not count
    last = cur_tic; if (best != cur || dist[cell] < near - 48) { cur = best; near = dist[cell]; since = cur_tic; }
    else if (cur_tic - since > 175) { rskip[best] = cur_tic + 1400; cur = -1; if (botlog) fprintf(botlog, "# %ld route stop %d skipped\n", cur_tic, best); return route_pick(start); }
    pass_mode = 1; allow_drop = 0; dijkstra(start); int kc;
    if (pick_goal(0) && pick_cost < tp(36, "P_NEARI", 250)) return 1;
    if (kill_mode() && nearest_reachable_kill(&kc) && kc < tp(37, "P_NEARK", 700)) return 1;
    allow_drop = drop; dijkstra(start);
    goal_kind = kind; goal_idx = idx; goal_cell = cell; goal_fx = fx; goal_fy = fy; if (kind == G_USE || kind == G_WALK) { walking = 0; rush = 0; }
    if (kind == G_STAGE) { tcur = idx; timed[idx].state = 0; }
    if (botlog) fprintf(botlog, "# %ld route kind=%d idx=%d at %.0f,%.0f drop=%d\n", cur_tic, kind, idx, fx, fy, drop);
    return 1;
}
static int sight_kill(void)
{
    int bi = -1, bc = -1, bd = 1 << 30; static mobj_t eye;
    for (int i = 0; i < nmons; i++) {
        mobj_t *m = mons[i].mo; if (!mon_alive(m) || cur_tic < mons[i].skip_until || mons[i].fails > 4 || boss_later(m) || in_poison_at(FI(m->x), FI(m->y))) continue;
        for (int cy = 0; cy < gh; cy += 6) for (int cx = 0; cx < gw; cx += 6) {
            int c = IDX(cx, cy); if (!okc[c] || dist[c] >= bd || (doorc[c] & 3)) continue;
            double x = gx0 + cx * CS, y = gy0 + cy * CS, d = hypot(x - FI(m->x), y - FI(m->y));
            if (d > 1000 || fabs(FI(m->z) - flr[c]) > d * 0.55) continue;
            eye = *players[consoleplayer].mo; eye.x = (fixed_t)(x * 65536); eye.y = (fixed_t)(y * 65536); eye.z = flr[c] << 16;
            eye.subsector = R_PointInSubsector(eye.x, eye.y);
            if (P_CheckSight(&eye, m)) { bd = dist[c]; bi = i; bc = c; }
        }
    }
    if (bi < 0) return 0;
    goal_kind = G_KILL; goal_idx = bi; goal_cell = bc; goal_fx = gx0 + (bc % gw) * CS; goal_fy = gy0 + (bc / gw) * CS; return 1;
}
static void refresh_items(void)
{
    if (nocheat()) for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {      // clips and guns dropped by monsters
        if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
        mobj_t *m = (mobj_t *)t; if (!(m->flags & MF_SPECIAL) || !(m->flags & MF_DROPPED)) continue;
        int known = 0; for (int i = 0; i < nitems && !known; i++) known = items[i].mo == m && !items[i].done;
        if (!known && nitems < 600) items[nitems++] = (item_t){FI(m->x), FI(m->y), m->type, 0, FI(m->z), m, m->sprite, 1};
    }
    // items fall when their floor lowers (donut pillar, lifts): keep the live height
    for (int i = 0; i < nitems; i++) {
        if (items[i].done) continue;
        if (nocheat() && !item_exists(i)) { items[i].done = 1; continue; }
        mobj_t *m = items[i].mo; int nz = FI(m->z);
        if (abs(nz - items[i].z) > 24 && (m->flags & MF_SPECIAL)) { if (botlog) fprintf(botlog, "# item %d z %d -> %d\n", i, items[i].z, nz); items[i].z = nz; }
    }
}
// the goal was found with drops allowed: can we get back from there? If not, flag everything beyond and say no
static int no_return(int start)
{
    if (!fast_mode() || allow_oneway || goal_cell < 0) return 0;
    int g = goal_cell, sm = pass_mode, sd = allow_drop; pass_mode = 1; allow_drop = 1; dijkstra(g);
    int bad = dist[start] >= (1 << 30);
    if (bad) {
        for (int i = 0; i < nitems; i++) if (!items[i].done && best_cell_item(items[i].x, items[i].y, items[i].z) >= 0) oneway_item[i] = 1;
        for (int i = 0; i < numlines && i < 8192; i++) if (lines[i].special) { double a, b; if (stand_cell_for_line(&lines[i], &a, &b) >= 0) oneway_line[i] = 1; }
        if (botlog) fprintf(botlog, "# %ld no way back from goal %d/%d\n", cur_tic, goal_kind, goal_idx);
    }
    pass_mode = sm; allow_drop = sd; dijkstra(start); return bad;
}
static void plan_goal(long tic)
{
    allow_oneway = 0;
    refresh_items();
    mobj_t *mo = players[consoleplayer].mo;
    exit_ok = 0;
    rebuild();
    int start = cell_of(FI(mo->x), FI(mo->y)); int actual_start = start;
    // the cell under the player may be blocked by a solid thing / wall proximity: force it
    okc[start] = 1;
    { int any = 0, cx0 = start % gw, cy0 = start / gw;
      for (int dy = -1; dy <= 1 && !any; dy++) for (int dx = -1; dx <= 1; dx++) if ((dx || dy) && okc[IDX(cx0 + dx, cy0 + dy)]) { any = 1; break; }
      for (int r = 2; r <= 5 && !any; r++) {
          int bd2 = 1 << 30, bc = -1;
          for (int dy = -r; dy <= r; dy++) for (int dx = -r; dx <= r; dx++) {
              int x = cx0 + dx, y = cy0 + dy; if (x < 0 || y < 0 || x >= gw || y >= gh) continue;
              if (okc[IDX(x, y)] && dx * dx + dy * dy < bd2 && (dx || dy)) { bd2 = dx * dx + dy * dy; bc = IDX(x, y); }
          }
          if (bc >= 0) { start = bc; any = 1; }
      } }
    int ok0 = goal_kind, oi0 = goal_idx;
    plan_start = (start != actual_start) ? start : -1;
    {
        { static int why_done; const char *w = getenv("DG_BOT_WHY");
          if (w && !why_done && tic >= atol(w)) { why_done = 1;
              for (int ps = 0; ps < 3; ps++) { pass_mode = ps ? 1 : 0; allow_drop = ps == 2; dijkstra(start);
                  if (getenv("DG_BOT_SECSTAT") && ps == 2) {
                      static int cnt_ok[1024], cnt_reach[1024]; memset(cnt_ok, 0, sizeof cnt_ok); memset(cnt_reach, 0, sizeof cnt_reach);
                      for (size_t c = 0; c < (size_t)gw * gh; c++) { int sc = (int)(csecs[c]); if (sc < 1024) { cnt_ok[sc] += okc[c]; cnt_reach[sc] += okc[c] && dist[c] < (1 << 30); } }
                      for (const char *q = getenv("DG_BOT_SECSTAT"); *q;) { int sc = atoi(q); fprintf(stderr, "secstat %d ok=%d reached=%d floor=%d ceil=%d\n", sc, cnt_ok[sc], cnt_reach[sc], FI(sectors[sc].floorheight), FI(sectors[sc].ceilingheight)); while (*q && *q != ',') q++; if (*q) q++; } }
                  for (int i = 0; i < nitems; i++) if (!items[i].done) {
                      int c = best_cell_item(items[i].x, items[i].y, items[i].z);
                      { int ic = cell_of(items[i].x, items[i].y); sector_t *isc = sector_at(items[i].x, items[i].y); if (ps == 0) fprintf(stderr, "whycell item %d ok=%d blk=%d flr=%d cmin=%d sec=%d f=%d c=%d solid=%d\n", i, okc[ic], blk[ic], flr[ic], cmin[ic], (int)(isc - sectors), FI(isc->floorheight), FI(isc->ceilingheight), solidc[ic]); }
                      fprintf(stderr, "why pass%d item %d type=%d at %d,%d z=%d cell=%d dist=%d\n", ps, i, items[i].type, items[i].x, items[i].y, items[i].z, c, c >= 0 ? dist[c] : -1); } } } }
        int got = 0;
        if (fast_mode()) {
            int left = 0; for (int i = 0; i < nitems; i++) left += !items[i].done && !items[i].extra && item_wanted(i);
            if (kill_mode()) for (int i = 0; i < nmons; i++) left += mon_alive(mons[i].mo);
            if (nocheat() && all_done_tic && cur_tic - all_done_tic > (long)tp(30, "P_TAIL", 1500)) left = 0;      // everything counted is done: leftovers and levers only for so long
            if (!left && all_done_tic && cur_tic - all_done_tic < 5000 && nocheat()) { pass_mode = 1; allow_drop = 0; dijkstra(start); got = pick_goal(0); }      // but what can be had without a lever is taken along
            if (!got && !left && is_d2() && forced_line >= 0) { pass_mode = 1; allow_drop = 0; dijkstra(start); got = pick_goal(0); }      // a lift on the way out: its switch first
            if (!got && !left && !tele_open && nsteps) got = step_pick(start, 1);      // scripted steps still to do come before the exit, through teleporters too
            if (!got && !left && !tele_open) {
                exit_ok = 1; rebuild(); okc[start] = 1;
                for (int ps = 1; ps < 3 && !got; ps++) { pass_mode = ps ? 1 : 0; allow_drop = ps == 2; dijkstra(start); got = pick_goal(2); }
                if (!got) { exit_ok = 0; rebuild(); okc[start] = 1; exit_dead = 1; got = step_pick(start, 1); exit_dead = 0; }      // no way to the exit on foot: the manoeuvre that leads there (E3M6: the jump), at once
            }
        }
        if (!got) got = (tcur >= 0 && timed[tcur].state == 1) ? timed_pick(start) : 0;   // a timed run goes on until it succeeds or fails
        int late = nroute || ntimed && (timed[0].tries || timed[0].done);   // behind the timed lift: clear the area before the next lever
        if (!got && nocheat() && scur < 0) for (int i = 0; i < nsteps && !got; i++)      // standing where a manoeuvre begins: that first, even with only a few monsters left
            if (!steps[i].done && !steps[i].late && mons_left() <= steps[i].left && !step_useless(i) && hypot(steps[i].x - FI(mo->x), steps[i].y - FI(mo->y)) < 24) {
                pass_mode = 1; allow_drop = 0; dijkstra(start); goal_kind = G_STEP; goal_idx = i; goal_cell = start; goal_fx = steps[i].x; goal_fy = steps[i].y; got = 1; }
        if (!got && nocheat() && kill_mode() && players[consoleplayer].itemcount >= totalitems && mons_left() && mons_left() <= 3) {      // only a few monsters left: go where they can be seen before trying levers again
            int kc; pass_mode = 1; allow_drop = 0; dijkstra(start); got = nearest_reachable_kill(&kc) || sight_kill();
        }
        if (!got && fast_mode()) got = route_pick(start);
        if (!got && fast_mode()) got = step_pick(start, 0);
        if (!got && !late) got = plan_pick(start, 0);
        static const int pm[3] = {0, 1, 1}, ad[3] = {0, 0, 1};
        // items first: strict, then relaxed ledges, then allow drops
        if (!got) { int bestps = -1, bestcost = 1 << 30;
          int big = fast_mode() && (size_t)gw * gh > 450000;      // huge maps: one pass if possible
          for (int ps = big; ps < 3; ps++) {
              if (big && bestps >= 0) break;
              pass_mode = pm[ps]; allow_drop = ad[ps]; dijkstra(start);
              if (pick_goal(0)) { int cst = pick_cost + ps * (int)tp(13, "P_RELAX", 350) + (forced_item >= 0 || forced_line >= 0 ? -100000 : 0); if (cst < bestcost) { bestcost = cst; bestps = ps; } }
              if (bestps == 0 && ps == 0 && pick_cost < 350) break;
          }
          if (bestps >= 0) { pass_mode = pm[bestps]; allow_drop = ad[bestps]; dijkstra(start); got = pick_goal(0);
              if (got && bestps == 2 && forced_item < 0 && no_return(start)) { pass_mode = 1; allow_drop = 0; dijkstra(start); got = pick_goal(0); }
              if (fast_mode() && forced_item < 0 && forced_line < 0) {   // a monster nearer than the item first
                  int gk = goal_kind, gi = goal_idx, gc = goal_cell; double gx = goal_fx, gy = goal_fy; int kc, ic = pick_cost;
                  if (kill_mode() && nearest_reachable_kill(&kc) && kc < ic * tp(11, "P_KPREF", 1)) got = 1; else { goal_kind = gk; goal_idx = gi; goal_cell = gc; goal_fx = gx; goal_fy = gy; }
              } } }
        if (!got && kill_mode()) { int kc; pass_mode = 1; allow_drop = 0; dijkstra(start); got = nearest_reachable_kill(&kc); }
        if (!got && late) got = plan_pick(start, 0);
        if (!got && fast_mode()) got = step_pick(start, 1);
        if (!got && fast_mode()) got = timed_pick(start);
        if (!got) got = plan_pick(start, 1);
        // switches / walk triggers: no drops first, then with drops
        for (int ps = 1; ps < 3 && !got; ps++) { pass_mode = pm[ps]; allow_drop = ad[ps]; dijkstra(start); got = pick_goal(1); if (got && ps == 2 && no_return(start)) got = pick_goal(1); }
        if (!got && kill_mode()) { pass_mode = 1; allow_drop = 0; dijkstra(start); got = sight_kill(); }
        if (!got && kill_mode()) {      // monsters left that cannot even be seen: levers may open or raise their place
            int left = 0; for (int i = 0; i < nmons; i++) left += mon_alive(mons[i].mo);
            if (left) { force_levers = 1; for (int ps = 1; ps < 3 && !got; ps++) { pass_mode = pm[ps]; allow_drop = ad[ps]; dijkstra(start); got = pick_goal(1); } force_levers = 0; }
        }
        if (!got && fast_mode() && !tele_open) {
            int ex = 0; for (int i = 0; i < numlines; i++) ex += exit_normal(lines[i].special);
            if (!ex) { tele_open = 1; rebuild(); okc[start] = 1; }
        }
        if (!got && fast_mode()) {      // one-shot triggers that were tried but still carry their special did not fire: try again before leaving
            static unsigned char again[8192]; int n = 0;
            for (int i = 0; i < numlines && i < 8192; i++) if (line_tried[i] && again[i] < 4 && one_shot(lines[i].special)) { line_tried[i] = 0; again[i]++; n++; }
            if (n) { memset(tried, 0, sizeof tried); for (int ps = 1; ps < 3 && !got; ps++) { pass_mode = pm[ps]; allow_drop = ad[ps]; dijkstra(start); got = pick_goal(1); } }
        }
        if (!got && fast_mode()) {      // nothing else is left: now take the one way drops
            allow_oneway = 1; pass_mode = 1; allow_drop = 1; dijkstra(start); got = pick_goal(0); if (!got) got = pick_goal(1);
        }
        if (!got && fast_mode()) {      // things are left: forget everything that was given up and sweep once more before leaving
            static int sweeps; int left = 0; for (int i = 0; i < nitems; i++) left += !items[i].done && !items[i].extra && item_wanted(i);
            if (kill_mode()) for (int i = 0; i < nmons; i++) left += mon_alive(mons[i].mo);
            if (nocheat() && players[consoleplayer].itemcount >= totalitems && players[consoleplayer].killcount >= totalkills && sweeps >= 1) left = 0;
            if (left && sweeps < 5) {
                sweeps++; if (botlog) fprintf(botlog, "# %ld sweep %d: %d left\n", tic, sweeps, left);
                memset(tried, 0, sizeof tried); memset(lift_dead, 0, sizeof lift_dead); memset(oneway_item, 0, sizeof oneway_item); memset(oneway_line, 0, sizeof oneway_line);
                memset(sp_item, 0, sizeof sp_item); memset(sp_mon, 0, sizeof sp_mon); memset(sp_line, 0, sizeof sp_line); for (int i = 0; i < nmons; i++) { mons[i].fails = 0; mons[i].skip_until = mons[i].aim_skip = 0; }
                for (int i = 0; i < numlines && i < 8192; i++) if (!one_shot(lines[i].special) || lines[i].special) line_tried[i] = 0;
                if (tempblk) memset(tempblk, 0, (size_t)gw * gh);
                grid_gen++; goal_kind = G_NONE; return;
            }
        }
        if (!got && fast_mode()) { exit_ok = 1; rebuild(); okc[start] = 1; }
        // exit: no drops if possible
        for (int ps = 1; ps < 3 && !got; ps++) { pass_mode = pm[ps]; allow_drop = ad[ps]; dijkstra(start); got = pick_goal(2); }
        if (!got && fast_mode()) { force_levers = 1; for (int ps = 1; ps < 3 && !got; ps++) { pass_mode = pm[ps]; allow_drop = ad[ps]; dijkstra(start); got = pick_goal(1); } force_levers = 0; }
        if (!got) goal_kind = G_NONE;
    }
    if (goal_kind != ok0 || goal_idx != oi0) { goal_since = tic; stuck_stage = 0; }
    if (botlog) { fprintf(botlog, "# %ld goal kind=%d idx=%d cell=%d", tic, goal_kind, goal_idx, goal_cell); if (goal_kind == G_ITEM) fprintf(botlog, " item type=%d at %d,%d z=%d cellflr=%d", items[goal_idx].type, items[goal_idx].x, items[goal_idx].y, items[goal_idx].z, flr[goal_cell]); fprintf(botlog, "\n"); }
    static long cand_at = -2; static int cand_done;
    if (cand_at == -2) { const char *e = getenv("DG_BOT_CAND"); cand_at = e ? atol(e) : -1; }
    int want_cand = cand_at >= 0 && tic >= cand_at && !cand_done; if (want_cand) cand_done = 1;
    if (botlog && (goal_kind == G_NONE || want_cand)) {
        int reach = 0, un = 0, ex = 0; for (size_t i = 0; i < (size_t)gw * gh; i++) reach += dist[i] < (1 << 30);
        for (int i = 0; i < nitems; i++) un += !items[i].done && !tried[i];
        for (int i = 0; i < numlines; i++) if (exit_normal(lines[i].special)) ex++;
        for (int k = 0; k < 8; k++) { static const int dx[8] = {1, -1, 0, 0, 1, 1, -1, -1}, dy[8] = {0, 0, 1, -1, 1, -1, 1, -1}; int nc = start + dx[k] + dy[k] * gw; fprintf(botlog, "#   nb%d ok=%d flr=%d door=%d temp=%d (me flr=%d)\n", k, okc[nc], flr[nc], doorc[nc], tempblk ? tempblk[nc] : -1, flr[start]); }
        for (int i = 0; i < numlines && i < 8192; i++) { line_t *l = &lines[i]; if (!(walk_spec(l->special) || use_spec(l->special))) continue; double tx, ty; int c = stand_cell_for_line(l, &tx, &ty); fprintf(botlog, "#   cand line %d spec %d tried=%d cell=%d dist=%d\n", i, l->special, line_tried[i], c, c >= 0 ? dist[c] : -1); }
        fprintf(botlog, "#   NONE: reachable cells=%d unvisited items=%d exits=%d start=%d ok=%d\n", reach, un, ex, start, okc[start]);
    }
}

static long dump_at = -1;
static void dump_grid(long tic, double px, double py)
{
    char fn[64]; snprintf(fn, sizeof fn, "grid_%ld.ppm", tic);
    FILE *f = fopen(fn, "wb"); if (!f) return;
    int Z = 3; fprintf(f, "P6\n%d %d\n255\n", gw * Z, gh * Z);
    unsigned char *pth = calloc((size_t)gw * gh, 1);
    for (int c = goal_cell, n = 0; c >= 0 && n < 20000; c = par[c], n++) pth[c] = 1;
    int me = cell_of((int)px, (int)py);
    for (int y = gh - 1; y >= 0; y--) for (int zy = 0; zy < Z; zy++) for (int x = 0; x < gw; x++) for (int zx = 0; zx < Z; zx++) {
        int c = IDX(x, y); unsigned char r = 10, g = 10, b = 14;
        if (okc[c]) { r = g = b = 60 + (nearw[c] ? 0 : 30); if (doorc[c] & 1) { r = 40; g = 160; b = 60; } if (doorc[c] & 2) { r = 40; g = 140; b = 160; } if (softc[c]) { r = 60; g = 60; b = 200; } }
        else if (blk[c]) { r = 150; g = 30; b = 30; } else if (solidc[c]) { r = 200; g = 120; b = 30; }
        else { r = 70; g = 40; b = 90; }
        if (dist[c] < (1 << 30) && okc[c]) { g += 70; r = r > 20 ? r - 20 : r; }
        if (pth[c]) { r = 0; g = 230; b = 230; }
        if (c == goal_cell) { r = 255; g = 255; b = 0; }
        if (c == me) { r = g = b = 255; }
        fputc(r, f); fputc(g, f); fputc(b, f);
    }
    free(pth); fclose(f);
    { int mcx = me % gw, mcy = me / gw;
      for (int y = mcy + 8; y >= mcy - 8; y--) {
        for (int x = mcx - 14; x <= mcx + 14; x++) {
            if (x < 0 || y < 0 || x >= gw || y >= gh) { fputc(' ', stderr); continue; }
            int c = IDX(x, y); char ch = '?';
            if (c == me) ch = '@'; else if (blk[c]) ch = '#'; else if (solidc[c]) ch = 'S'; else if (!okc[c]) ch = 'x';
            else if (doorc[c] & 2) ch = 'L'; else if (doorc[c] & 1) ch = 'D'; else ch = '.';
            fputc(ch, stderr);
        }
        fputc(' ', stderr);
        for (int x = mcx - 14; x <= mcx + 14; x++) {
            if (x < 0 || y < 0 || x >= gw || y >= gh) { fputs("   ", stderr); continue; }
            fprintf(stderr, "%3d", flr[IDX(x, y)]);
        }
        fputc('\n', stderr);
      } }
    fprintf(stderr, "dumped %s origin %d %d cell %d\n", fn, gx0, gy0, CS);
}
static void note_end(void); static void load_state(void); static void save_state(const char *f);
static void bot_play(long tic)
{
    cur_tic = tic;
    player_t *p = &players[consoleplayer]; mobj_t *mo = p->mo;
    if (gamestate != GS_LEVEL) {
        if (phase == 4) { phase = 5; done_tic = tic; release_all(tic); note_end(); }
        return;
    }
    double px = mo->x / 65536.0, py = mo->y / 65536.0;
    // touch detection
    for (int i = 0; i < nitems; i++)
        if (!items[i].done && fabs(items[i].x - px) < 34 && fabs(items[i].y - py) < 34 && items[i].z - FI(mo->z) <= 56 && items[i].z - FI(mo->z) >= -8) {
            touched[i] = 1;
            if (!nocheat() || !item_exists(i)) { items[i].done = 1; item_later[i] = 0; }
            else if (fabs(items[i].x - px) < 30 && fabs(items[i].y - py) < 30) item_later[i] = tic + 700;      // touched but refused: full
        }
    if (botlog && tic % 4 == 0) fprintf(botlog, "%ld %.1f %.1f %.1f\n", tic, px, py, BAM2DEG(mo->angle));

    if (tempblk && tempexp) {
        // expire temp blocks every 700 tics
        static long last_clear; if (tic - last_clear > 700) { memset(tempblk, 0, (size_t)gw * gh); last_clear = tic; }
    }
    if (verb_from >= 0 && tic >= verb_from && botlog) fprintf(botlog, "V %ld %.0f %.0f ang=%.0f kind=%d idx=%d cell=%d me=%d dist=%d wait=%ld z=%d sf=%d sc=%d fwd=%d tgt=%.0f,%.0f j=%d l70=%d rush=%d\n", tic, px, py, BAM2DEG(mo->angle), goal_kind, goal_idx, goal_cell, cell_of((int)px,(int)py), dist[cell_of((int)px,(int)py)], wait_until, FI(mo->z), FI(mo->subsector->sector->floorheight), FI(mo->subsector->sector->ceilingheight), fwd_cnt, dbg_tx, dbg_ty, dbg_j, getenv("DG_BOT_SECV") ? FI(sectors[atoi(getenv("DG_BOT_SECV"))].ceilingheight) : 0, rush);
    if (dump_at >= 0 && tic == dump_at) dump_grid(tic, px, py);
    {   // The end room (sector special 11) clears god mode every tic but not invulnerability: type that cheat right before
        // the teleporter; once all monsters there are dead typing it again ends it. Other keys would break the sequence.
        static long typing; int left = 0; for (int i = 0; i < nmons; i++) left += mon_alive(mons[i].mo);
        int inv = p->powers[pw_invulnerability] > 0, room = mo->subsector->sector->special == 11;
        if (tic < typing) { release_all(tic); return; }
        if (kill_mode() && ((!room && tele_open && goal_kind == G_EXIT_WALK && left && !inv && hypot(goal_fx - px, goal_fy - py) < 150) || (room && !left && p->powers[pw_invulnerability] > 40))) {
            ns = si = 0; long t = tic + 3; for (const char *c = "idbeholdv"; *c; c++, t += 4) sched_key(t, *c, 2);
            typing = t + 2; release_all(tic); return;
        }
    }
    if (nocheat()) {      // standing in poison and getting nowhere: drop the goal and leave
        static double hx, hy; static long hs;
        if (scur >= 0 || !hurt_floor(mo->subsector->sector) || hypot(px - hx, py - hy) > 90) { hx = px; hy = py; hs = tic; }
        else if (tic - hs > 70 && is_d2() && lift_out()) {
            forced_line = forced_item = -1; walking = 0; goal_kind = G_NONE; next_plan = 0; hs = tic;
            if (botlog) fprintf(botlog, "# %ld out of the poison by the lift at line %d\n", tic, steps[scur].op[1].a);
        }
        else if (tic - hs > 70) {
            if ((goal_kind == G_USE || goal_kind == G_WALK) && goal_idx < 8192) line_tried[goal_idx] = 1;
            else if (goal_kind == G_ITEM) item_later[goal_idx] = tic + 500;
            else if (goal_kind == G_KILL) mons[goal_idx].skip_until = tic + 500;
            forced_line = forced_item = -1; walking = 0; scur = -1; goal_kind = G_NONE; next_plan = 0; hs = tic;
            if (botlog) fprintf(botlog, "# %ld leaving the poison\n", tic);
            leave_until = tic + 150;
        }
        if (tic < leave_until && hurt_floor(mo->subsector->sector)) {      // shortest way to a safe cell
            static int lc = -1; static long lt = -100;
            if (tic - lt > 30) { lt = tic; rebuild(); int st = cell_of((int)px, (int)py); okc[st] = 1; pass_mode = 1; allow_drop = 1; dijkstra(st); lc = -1; int b = 1 << 30;
                for (int c = 0; c < gw * gh; c++) if (okc[c] && dist[c] < b && !hurt_floor(&sectors[csecs[c]])) { b = dist[c]; lc = c; }
                goal_kind = G_NONE; }
            double tx, ty; int st;
            if (lc >= 0) { aim_update(tic); if (path_next(cell_of((int)px, (int)py), lc, &tx, &ty, &st)) { aim_hold = 0; drive(tic, tx, ty, 16.5); next_plan = 0; return; } }
        }
    }
    { static double ox, oy; if (fast_mode() && nteles && hypot(px - ox, py - oy) > 60) next_plan = 0; ox = px; oy = py; }
    if (in_end_room() && mons_left()) {      // no planning in here, only shooting
        if (scur >= 0) scur = -1;
        aim_update(tic); face_travel = 0; double ex = tp(27, "P_ENDX", 0), ey = tp(28, "P_ENDY", 0);
        if (ex != 0) { aim_hold = 0; drive(tic, ex, ey, 16.5); } else { aim_hold = 1; drive(tic, px, py + 20, 16.5); }
        return;
    }
    if (fast_mode()) {
        if (scur >= 0) { if (step_run(tic)) return; scur = -1; goal_kind = G_NONE; next_plan = 0; }
        aim_update(tic); face_travel = 0;
        if (tic < wait_until) { drive(tic, px, py, 0); return; }
        if (goal_kind == G_KILL && !mon_alive(mons[goal_idx].mo)) { goal_kind = G_NONE; next_plan = 0; }
        if (goal_kind == G_STEP && hypot(goal_fx - px, goal_fy - py) < 26) { scur = goal_idx; sop = 0; spre = 0; sop_tic = tic; if (botlog) fprintf(botlog, "# %ld step %d starts\n", tic, scur); return; }
        if (goal_kind == G_STAGE) {
            sector_t *pad = NULL; line_t *l = &lines[timed[tcur].line]; pad = lift_s[l->backsector - sectors] ? l->backsector : l->frontsector;
            if (hypot(goal_fx - px, goal_fy - py) < 32) {
                drive(tic, goal_fx, goal_fy, 3);
                static long arrived; if (tic - arrived > 400) arrived = tic;
                if (!pad->specialdata && (!aim_mo || tic - arrived > 60)) { timed[tcur].state = 1; timed[tcur].tries++; goal_kind = G_NONE; next_plan = 0; if (botlog) fprintf(botlog, "# %ld timed run %d -> %d\n", tic, timed[tcur].trig, timed[tcur].line); }
                else return;
            }
        }
        if (goal_kind == G_TIMED) {
            line_t *l = &lines[timed[tcur].line];
            static long on_pad; sector_t *ms = mo->subsector->sector;
            if (!((ms == l->frontsector || ms == l->backsector) && lift_s[ms - sectors] && !l->special)) on_pad = tic;
            int in = hypot(timed[tcur].tx - px, timed[tcur].ty - py) < 40 || tic - on_pad > 45;
            if (in || tic - goal_since > 260) {
                timed[tcur].done = in;
                if (botlog) fprintf(botlog, "# %ld timed run %s after %ld tics at %.0f %.0f\n", tic, in ? "ok" : "FAILED", tic - goal_since, px, py);
                timed[tcur].state = 0; tcur = -1; timed_run = 0; goal_kind = G_NONE; next_plan = 0; memset(tried, 0, sizeof tried);
            }
        }
        goto fast_goal;
    }
    if (tic < wait_until) { emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_RSHIFT); return; }
    if (tic < fight_until && fight_target && fight_target->health > 0 && (fight_target->flags & MF_SHOOTABLE)) {
        double fx = fight_target->x / 65536.0, fy = fight_target->y / 65536.0;
        double err = BAM2DEG(ang_to(fx - px, fy - py) - mo->angle);
        double rate = turn_held < 6 ? 1.76 : 3.52; int turn = 0;
        if (err > rate * 0.6) turn = 1; else if (err < -rate * 0.6) turn = -1;
        emit(tic, turn > 0, KEY_LEFTARROW); emit(tic, turn < 0, KEY_RIGHTARROW); turn_held = turn ? turn_held + 1 : 0;
        emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_RSHIFT); emit(tic, 0, KEY_DOWNARROW); emit(tic, 0, KEY_STRAFE_L); emit(tic, 0, KEY_STRAFE_R);
        emit(tic, fabs(err) < 5, KEY_FIRE);
        return;
    }
    emit(tic, 0, KEY_FIRE);
    if (tic < fire_until) { emit(tic, 1, KEY_FIRE); emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_RSHIFT); emit(tic, 0, KEY_LEFTARROW); emit(tic, 0, KEY_RIGHTARROW); return; }
    emit(tic, 0, KEY_FIRE);
    if (tic < back_until) { emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_RSHIFT); emit(tic, 1, KEY_DOWNARROW); emit(tic, 0, KEY_LEFTARROW); emit(tic, 0, KEY_RIGHTARROW); return; }
    emit(tic, 0, KEY_DOWNARROW);
fast_goal:
    static long last_plan = -100;
    if (nocheat() && (goal_kind == G_NONE || tic >= next_plan) && tic - last_plan < 4) { if (goal_kind == G_NONE) { drive(tic, px, py, 0); return; } }
    else if (goal_kind == G_NONE || tic >= next_plan) {
        last_plan = tic; plan_goal(tic); next_plan = tic + (timed_run ? 8 : forced_item >= 0 ? 40 : (long)tp(14, "P_PLAN", 105)); }
    if (goal_kind == G_NONE) { if (fast_mode()) { for (int i = 0; i < numlines && i < 8192; i++) if (lift_spec(lines[i].special)) line_tried[i] = 0;   // repeatable lifts may be needed again
        wait_until = tic + 18; next_plan = 0; } release_all(tic); return; }

    // goal completion
    if (forced_line >= 0 && forced_lift >= 0 && sectors[forced_lift].floorheight < forced_lift_f - (8 << 16)) {
        forced_line = -1; forced_lift = -1; line_tried[goal_idx < 8192 ? goal_idx : 0] = 1; walking = 0; goal_kind = G_NONE; next_plan = 0; wait_until = tic + 1; return;
    }
    if (goal_kind == G_ITEM && items[goal_idx].done) { goal_kind = G_NONE; next_plan = 0; return; }
    if (fast_mode()) {      // time spent per goal, summed over all attempts: goals that alternate must not go on forever
        static int resets; static long last_lines = -1; long nl = 0;
        for (int i = 0; i < numlines && i < 8192; i++) nl += nocheat() ? !lines[i].special : line_tried[i];      // really used up triggers
        if (last_lines >= 0 && nl > last_lines && resets < 200) { resets++; memset(lift_dead, 0, sizeof lift_dead); grid_gen++; memset(tried, 0, sizeof tried); memset(oneway_item, 0, sizeof oneway_item); memset(oneway_line, 0, sizeof oneway_line); memset(sp_item, 0, sizeof sp_item); memset(sp_mon, 0, sizeof sp_mon); for (int i = 0; i < nmons; i++) mons[i].fails = 0; }   // a trigger was used: everything may be reachable now
        last_lines = nl;
        if (nocheat() && goal_kind == G_STEP && goal_idx < 64 && !aim_mo && ++sp_step[goal_idx] > 2000) { steps[goal_idx].done = 1; goal_kind = G_NONE; next_plan = 0; return; }
        if (goal_kind == G_ITEM && ++sp_item[goal_idx] > (nocheat() && !(items[goal_idx].mo->flags & MF_COUNTITEM) && !is_key(items[goal_idx].spr) ? (mons_left() ? 400 : 2000) : 1000)) { tried[goal_idx] = 1; if (nocheat()) { forced_item = forced_line = -1; forced_lift = -1; } goal_kind = G_NONE; next_plan = 0; return; }
        if (goal_kind == G_KILL && ++sp_mon[goal_idx] > 1000 + mons[goal_idx].mo->info->spawnhealth) { mons[goal_idx].fails = 9; goal_kind = G_NONE; next_plan = 0; return; }
        if ((goal_kind == G_USE || goal_kind == G_WALK) && goal_idx < 8192 && ++sp_line[goal_idx] > 1200) { sp_line[goal_idx] = 600; line_tried[goal_idx] = 1; walking = 0; forced_line = -1; goal_kind = G_NONE; next_plan = 0; return; }
    }
    static int pg_kind = -1, pg_idx = -1; static long pg_tic; static double pg_best;
    { mobj_t *pm = players[consoleplayer].mo; double pd = hypot(goal_fx - pm->x / 65536.0, goal_fy - pm->y / 65536.0);
      if (pg_kind != goal_kind || pg_idx != goal_idx) { pg_kind = goal_kind; pg_idx = goal_idx; pg_tic = tic; pg_best = pd; }
      else if (pd < pg_best - 24) { pg_best = pd; pg_tic = tic; } }
    if (tic - goal_since > 2500 || (goal_kind == G_ITEM && tic - pg_tic > 700 && tic - goal_since > 700)) {      // give up on this goal
        if (goal_kind == G_ITEM) tried[goal_idx] = 1;
        else if (goal_kind == G_KILL) { mons[goal_idx].fails++; mons[goal_idx].skip_until = tic + 700; }
        else if (goal_kind == G_USE || goal_kind == G_WALK) { line_tried[goal_idx] = 1; walking = 0; }
        if (botlog) fprintf(botlog, "# %ld goal timeout kind=%d idx=%d\n", tic, goal_kind, goal_idx);
        if (goal_idx == rehearse_line) { rehearsed[goal_idx] = 1; rehearse_line = -1; line_tried[goal_idx] = 0; }
        goal_kind = G_NONE; next_plan = 0; return;
    }

    int me = cell_of((int)px, (int)py);
    double gcx = gx0 + (goal_cell % gw) * CS, gcy = gy0 + (goal_cell / gw) * CS;
    int at_goal = hypot(gcx - px, gcy - py) < 14;
    if (goal_kind == G_ITEM) at_goal = 0;           // items complete by touching
    if (goal_kind == G_EXIT_WALK && hypot(goal_fx - px, goal_fy - py) < 10) at_goal = 1;
    if (!at_goal && (goal_kind == G_USE || goal_kind == G_EXIT_USE) && hypot(gcx - px, gcy - py) < 14) at_goal = 1;
    if (fast_mode() && at_goal && (goal_kind == G_USE || goal_kind == G_EXIT_USE) && hypot(gcx - px, gcy - py) > 9 && hypot(mo->momx / 65536.0, mo->momy / 65536.0) > 0.5) at_goal = 0;

    if (at_goal && (goal_kind == G_USE || goal_kind == G_EXIT_USE)) {
        // face the line and press use
        emit(tic, 0, KEY_UPARROW); emit(tic, 0, KEY_RSHIFT);
        if (fast_mode()) { emit(tic, 0, KEY_DOWNARROW); emit(tic, 0, KEY_STRAFE_L); emit(tic, 0, KEY_STRAFE_R); emit(tic, 0, KEY_FIRE); }
        double err = BAM2DEG(ang_to(goal_fx - px, goal_fy - py) - mo->angle);
        double rate = turn_held < 6 ? 1.76 : 3.52; int turn = 0;
        if (err > rate * 0.75) turn = 1; else if (err < -rate * 0.75) turn = -1;
        emit(tic, turn > 0, KEY_LEFTARROW); emit(tic, turn < 0, KEY_RIGHTARROW); turn_held = turn ? turn_held + 1 : 0;
        if (!turn) {
            int shoot = goal_kind == G_USE && (lines[goal_idx].special == 46 || lines[goal_idx].special == 24 || lines[goal_idx].special == 47);
            if (shoot && !use_count && is_d2() && nocheat() && !bullet_weapon(tic)) return;
            if (shoot && !(use_count >= 5)) {      // gun trigger: fire in short bursts
                if (tic - last_use_tic > 16) { emit(tic, 1, KEY_FIRE); last_use_tic = tic; use_count++; }
                else if (tic - last_use_tic >= 3) emit(tic, 0, KEY_FIRE);
                if (use_count >= 5 && tic - last_use_tic > 16) { forced_line = -1; line_tried[goal_idx] = 1; use_count = 0; goal_kind = G_NONE; next_plan = 0; wait_until = tic + 70; }
            } else if (shoot) { forced_line = -1; line_tried[goal_idx] = 1; use_count = 0; goal_kind = G_NONE; next_plan = 0; wait_until = tic + 70; }
            else if (tic - last_use_tic > 12) {
                if (use_ok()) emit(tic, 1, KEY_USE);
                last_use_tic = tic; use_count++;
                if (use_count >= 3) {
                    forced_line = -1; line_tried[goal_idx] = 1; use_count = 0; goal_kind = G_NONE; next_plan = 0; wait_until = tic + (forced_item >= 0 || (fast_mode() && lift_spec(lines[goal_idx].special)) ? 2 : 70);
                }
            } else if (tic - last_use_tic >= 2) emit(tic, 0, KEY_USE);
        }
        return;
    }
    if (goal_kind == G_WALK && plan_rush_next()) {   // timed lift trigger: done the moment the line is crossed, even on the way
        static int tg = -1, ts; int ex = P_PointOnLineSide(mo->x, mo->y, &lines[goal_idx]);
        if (tg != goal_idx) { tg = goal_idx; ts = ex; }
        else if (ex != ts) { tg = -1; forced_line = -1; line_tried[goal_idx] = 1; walking = 0; goal_kind = G_NONE; next_plan = 0; wait_until = tic + 1; return; }
    }
    if (!at_goal && goal_kind == G_WALK && hypot(gcx - px, gcy - py) < 14) at_goal = 1;
    if (goal_kind == G_WALK && at_goal && !walking && goal_idx == rehearse_line) { rehearsed[goal_idx] = 1; rehearse_line = -1; line_tried[goal_idx] = 0; goal_kind = G_NONE; next_plan = 0; wait_until = tic + 2; return; }
    if (goal_kind == G_WALK && (at_goal || walking)) {
        line_t *l = &lines[goal_idx];
        double ax = FI(l->v1->x), ay = FI(l->v1->y), dx = FI(l->v2->x) - ax, dy = FI(l->v2->y) - ay, len = sqrt(dx * dx + dy * dy);
        double nx = dy / len, ny = -dx / len, mx = goal_fx, my = goal_fy;
        double side = (px - mx) * nx + (py - my) * ny;
        static int exact0; int exact = P_PointOnLineSide(mo->x, mo->y, l);
        if (!walking) { walking = 1; walk_s0 = side >= 0 ? 1 : -1; exact0 = exact; }
        if (walk_s0 * side < -10 || (exact != exact0 && plan_rush_next())) { forced_line = -1; line_tried[goal_idx] = 1; walking = 0; goal_kind = G_NONE; next_plan = 0; wait_until = tic + 2; return; }
        if (fast_mode()) {      // a shut door right in front of the line (E3M5: line 663): open it like on any other way
            int shut = 0;
            for (int d = 16; d <= 40; d += 8) {
                int qx = (int)(px - walk_s0 * nx * d), qy = (int)(py - walk_s0 * ny * d), c = cell_of(qx, qy); if (c < 0 || !(doorc[c] & 1)) continue;
                sector_t *sc = sector_at(qx, qy); if (FI(sc->ceilingheight - sc->floorheight) < 56) shut = 1;
            }
            if (shut && tic - last_use_tic > 40) { if (use_ok()) emit(tic, 1, KEY_USE); last_use_tic = tic; }
            else if (tic - last_use_tic >= 2) emit(tic, 0, KEY_USE);
        }
        steer(tic, mx - walk_s0 * nx * 30, my - walk_s0 * ny * 30, 0, 1);
        return;
    }
    if (nocheat() && goal_kind == G_EXIT_WALK && hypot(goal_fx - px, goal_fy - py) < 40) {      // walk over the line, not up to it
        double l = hypot(goal_fx - px, goal_fy - py) + 0.01, ux = (goal_fx - px) / l, uy = (goal_fy - py) / l; if (l < 3) { ux = 1; uy = 0; }
        exit_ok = 1; tele_go = tic; drive(tic, goal_fx + ux * 50, goal_fy + uy * 50, 16); return;
    }
    if (at_goal && goal_kind == G_EXIT_WALK) { goal_kind = G_NONE; return; }
    emit(tic, 0, KEY_USE);

    // path following
    double tx, ty; int steps;
    int target = goal_cell;
    if (plan_start >= 0 && plan_start != me && cell_of((int)px, (int)py) != plan_start && hypot(gx0 + (plan_start % gw) * CS - px, gy0 + (plan_start / gw) * CS - py) < 48) {
        steer(tic, gx0 + (plan_start % gw) * CS, gy0 + (plan_start / gw) * CS, 0, 1);
        goto stuckchk;
    }
    if (goal_kind == G_ITEM && hypot(goal_fx - px, goal_fy - py) < 40 && los_clear(px, py, goal_fx, goal_fy)) { steer(tic, goal_fx, goal_fy, 0, 1); }
    else if (dist[me] < (1 << 30) || me == cell_of((int)px, (int)py)) {
        if (!path_next(me, target, &tx, &ty, &steps)) {
            // in last cell: head for the goal point
            steer(tic, goal_kind == G_EXIT_WALK ? goal_fx : gcx, goal_kind == G_EXIT_WALK ? goal_fy : gcy, 0, 1);
        } else {
            {   // standing on a raised pad and the path leads down: press the pad's own lift switch (SR 62)
                sector_t *ps = mo->subsector->sector; int psi = (int)(ps - sectors);
                if (goal_kind != G_NONE && !(goal_kind == G_USE && goal_idx == forced_line) && lift_s[psi] && tic > lift_cool
                    && FI(ps->floorheight) - FI(lift_low[psi]) > 8 && FI(mo->z) >= FI(ps->floorheight) - 8 && path_tx_flr < FI(mo->z) - 24) {
                    int tl = -1;
                    for (int i = 0; i < numlines && i < 8192; i++) {
                        if (lines[i].tag != ps->tag) continue;
                        if (!lift_self[psi] && (lines[i].special == 62 || (is_d2() && lines[i].special == 123)) && lines[i].frontsector == ps) { tl = i; break; }
                        if (lift_self[psi] && (lines[i].special == 88 || (is_d2() && lines[i].special == 120)) && (lines[i].frontsector == ps || lines[i].backsector == ps)) { tl = i; break; }
                    }
                    if (tl >= 0) {
                        double fx, fy; int c = stand_cell_for_line(&lines[tl], &fx, &fy);
                        if (c >= 0) {
                            if (goal_kind == G_ITEM) { forced_item = goal_idx; forced_until = tic + 1500; }
                            lift_cool = tic + 300; line_tried[tl] = 0;
                            goal_kind = use_spec(lines[tl].special) ? G_USE : G_WALK; goal_idx = tl; goal_cell = c; goal_fx = fx; goal_fy = fy; walking = 0; use_count = 0;
                            forced_line = tl; forced_lift = psi; forced_lift_f = ps->floorheight; goal_since = tic; next_plan = 0;
                            if (botlog) fprintf(botlog, "# %ld on raised pad %d: pressing switch line %d\n", tic, psi, tl);
                            return;
                        }
                    }
                }
            }
            if ((goal_kind == G_ITEM || (fast_mode() && forced_line < 0 && goal_kind != G_TIMED)) && lift_ahead >= 0 && lift_ahead_d < 90 && (fast_mode() || !lift_self[lift_ahead]) && tic > lift_cool
                && sectors[lift_ahead].floorheight - lift_low[lift_ahead] > (8 << 16) && FI(sectors[lift_ahead].floorheight) > FI(mo->z) + 24) {
                int tl = -1;
                int tbd = 1 << 30;
                if (fast_mode() && lift_ahead < 2048) { lift_dead[lift_ahead] = 1; grid_gen++; dijkstra(me); }      // only triggers on our side of the lift
                for (int i = 0; i < numlines && i < 8192; i++) if (lift_spec(lines[i].special) && lines[i].tag == sectors[lift_ahead].tag && !plan_excl[i]) {
                    if (!fast_mode()) { tl = i; break; }
                    double ax, ay; int c = stand_cell_for_line(&lines[i], &ax, &ay); if (c < 0) continue;
                    int dd = (int)hypot(ax - px, ay - py); if (dist[c] < TELE_COST * 4 && dd < tbd) { tbd = dd; tl = i; }   // near the lift, so that it is still down when we get there
                }
                if (fast_mode() && lift_ahead < 2048) {
                    grid_gen++;
                    if (tl >= 0) lift_dead[lift_ahead] = 0;
                    else { if (botlog) fprintf(botlog, "# %ld lift %d cannot be called from here\n", tic, lift_ahead); goal_kind = G_NONE; next_plan = 0; return; }
                }
                if (tl >= 0) {
                    double fx, fy; int c = stand_cell_for_line(&lines[tl], &fx, &fy);
                    if (c >= 0) {
                        if (goal_kind == G_ITEM) forced_item = goal_idx;
                        forced_until = tic + 1500; lift_cool = tic + 400;
                        line_tried[tl] = 0; goal_kind = use_spec(lines[tl].special) ? G_USE : G_WALK; goal_idx = tl; goal_cell = c; goal_fx = fx; goal_fy = fy; walking = 0; use_count = 0;
                        forced_line = tl; forced_lift = lift_ahead; forced_lift_f = sectors[lift_ahead].floorheight; goal_since = tic; next_plan = 0;
                        if (botlog) fprintf(botlog, "# %ld lift %d raised: triggering line %d (item %d forced)\n", tic, lift_ahead, tl, forced_item);
                        return;
                    }
                }
            }
            // door ahead and closed -> open it, wait
            int wait_door = 0;
            for (int s = 0; s < 6; s++) {
                double dxn = cos((double)mo->angle * 2 * M_PI / 4294967296.0), dyn = sin((double)mo->angle * 2 * M_PI / 4294967296.0);
                if (fast_mode()) { double td = hypot(tx - px, ty - py) + 1e-6; dxn = (tx - px) / td; dyn = (ty - py) / td; }
                int c = cell_of((int)(px + dxn * (16 + s * 8)), (int)(py + dyn * (16 + s * 8)));
                if (doorc[c] & 1) {
                    sector_t *sc = sector_at((int)(px + dxn * (16 + s * 8)), (int)(py + dyn * (16 + s * 8)));
                    if (FI(sc->ceilingheight - sc->floorheight) < 56) wait_door = 1;
                }
            }
            if (wait_door) {
                face_travel = 1;
                if (tic - last_use_tic > 40) { if (use_ok()) emit(tic, 1, KEY_USE); last_use_tic = tic; }
                else if (tic - last_use_tic >= 2) emit(tic, 0, KEY_USE);
                if (fast_mode()) drive(tic, tx, ty, 4); else steer(tic, tx, ty, 0, 0);   // walk right up to it: another special line may lie in front
            } else {
                steer(tic, tx, ty, 1, 1);
            }
        }
    }
    stuckchk:
    // stuck detection
    { static long lift_on_since = -1;
      if (lift_s[csecs[cell_of((int)px, (int)py)]]) {
          if (lift_on_since < 0) lift_on_since = tic;
          if (tic - lift_on_since < 160) { lastx = px; lasty = py; lastpos_tic = tic; fwd_cnt = 0; }
      } else lift_on_since = -1; }
    if (tic - lastpos_tic >= 20) {
        double moved = hypot(px - lastx, py - lasty);
        if (moved < 6 && fwd_cnt >= 14 && tic - crush_wait > 25 && tic >= wait_until + 20) {
            stuck_stage++;
            if (botlog) {
                fprintf(botlog, "# %ld stuck stage %d at %.0f %.0f ang=%.0f goal=%d/%d\n", tic, stuck_stage, px, py, BAM2DEG(mo->angle), goal_kind, goal_idx);
                for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {
                    if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
                    mobj_t *m = (mobj_t *)t; if (m == mo) continue;
                    if (fabs(FI(m->x) - px) < 70 && fabs(FI(m->y) - py) < 70) fprintf(botlog, "#   mobj type=%d at %d,%d flags=%x health=%d\n", m->type, FI(m->x), FI(m->y), m->flags, m->health);
                }
                double dxn = cos((double)mo->angle * 2 * M_PI / 4294967296.0), dyn = sin((double)mo->angle * 2 * M_PI / 4294967296.0);
                for (int dd = 12; dd <= 60; dd += 16) {
                    sector_t *sc = sector_at((int)(px + dxn * dd), (int)(py + dyn * dd)); int c = cell_of((int)(px + dxn * dd), (int)(py + dyn * dd));
                    fprintf(botlog, "#   +%d sec=%d f=%d c=%d ok=%d door=%d blk=%d solid=%d soft=%d key=%d\n", dd, (int)(sc - sectors), FI(sc->floorheight), FI(sc->ceilingheight), okc[c], doorc[c], blk[c], solidc[c], softc[c], door_key[sc - sectors]);
                }
            }
            if (!tempblk) { tempblk = calloc((size_t)gw * gh, 1); tempexp = calloc(1, sizeof(long)); }
            if (stuck_stage >= 2) {
                double dxn = cos((double)mo->angle * 2 * M_PI / 4294967296.0), dyn = sin((double)mo->angle * 2 * M_PI / 4294967296.0);
                int c = cell_of((int)(px + dxn * 22), (int)(py + dyn * 22));
                tempblk[c] = 1;
                if (stuck_stage >= 4) { goal_kind = G_NONE; next_plan = 0; }
            }
            { mobj_t *best = NULL; double bd = 120;
              for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {
                  if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
                  mobj_t *m = (mobj_t *)t; if (m == mo || !(m->flags & MF_SHOOTABLE) || m->health <= 0) continue;
                  double d = hypot(FI(m->x) - px, FI(m->y) - py);
                  if (d < bd) { bd = d; best = m; }
              }
              if (best && nocheat() && best->type == MT_BARREL) { retreat_until = tic + 90; retreat_from = best; best = NULL; }      // not from here: back off, then shoot it
              if (best) { fight_target = best; fight_until = tic + 200; if (botlog) fprintf(botlog, "# %ld fighting type=%d\n", tic, best->type); }
              else if (stuck_stage >= 2) { fire_until = tic + 14; back_until = tic + 24; } }
            if (use_ok()) emit(tic, 1, KEY_USE);
            last_use_tic = tic;
        }
        lastx = px; lasty = py; lastpos_tic = tic; fwd_cnt = 0;
    }
}

// ---------------------------------------------------------------- driver
static long last_tic = -1;
static ev_t *rep; static int nrep, irep; static long rep_until = -1;
static void load_replay(const char *path, long until)
{
    FILE *f = fopen(path, "r"); if (!f) { perror(path); exit(1); }
    char line[128], d[16], k[32]; long t; int cap = 0;
    while (fgets(line, sizeof line, f)) {
        if (sscanf(line, "%ld %15s %31s", &t, d, k) != 3 || t >= until) continue;
        int key = k[1] ? (!strcmp(k, "up") ? KEY_UPARROW : !strcmp(k, "down") ? KEY_DOWNARROW : !strcmp(k, "left") ? KEY_LEFTARROW :
                  !strcmp(k, "right") ? KEY_RIGHTARROW : !strcmp(k, "fire") ? KEY_FIRE : !strcmp(k, "use") ? KEY_USE :
                  !strcmp(k, "strafel") ? KEY_STRAFE_L : !strcmp(k, "strafer") ? KEY_STRAFE_R : !strcmp(k, "enter") ? KEY_ENTER : !strcmp(k, "shift") ? KEY_RSHIFT : atoi(k)) : k[0];
        if (nrep >= cap) { cap = cap ? cap * 2 : 1 << 16; rep = realloc(rep, cap * sizeof *rep); if (!rep) { perror("replay"); exit(1); } }
        rep[nrep++] = (ev_t){t, !strcmp(d, "down"), key};
    }
    fclose(f); rep_until = until;
}

int Bot_Done(void) { return phase == 5 && 0; }
static long next_level_tic;     // the next level has started: the recording can be continued from here
// DG_BOT_STATEEVERY=N: the bot's memory every N tics as <STATEOUT>.<tic> (checkpoints without a stop) and the progress in <STATEOUT>.prog;
// DG_BOT_REF=<.prog of the best run>: stop when we have less than it had DG_BOT_REFLAG (2000) tics ago
static int checkpoint(long tic)
{
    static int every = -1, nref, lag = 2000; static long last; static int (*ref)[2]; static FILE *prog; static const char *f;
    if (every < 0) { const char *e = getenv("DG_BOT_STATEEVERY"); every = e ? atoi(e) : 0; f = getenv("DG_BOT_STATEOUT"); char b[600]; if (every && f) { snprintf(b, sizeof b, "%s.prog", f); prog = fopen(b, "w"); }
        const char *g = getenv("DG_BOT_REFLAG"); if (g) lag = atoi(g); const char *r = getenv("DG_BOT_REF"); FILE *q = r ? fopen(r, "r") : NULL; if (q) { ref = malloc(sizeof *ref * 4000); while (nref < 4000 && fscanf(q, "%d %d", &ref[nref][0], &ref[nref][1]) == 2) nref++; fclose(q); } }
    if (!every || !f || phase != 4 || gamestate != GS_LEVEL || tic == last || tic % 250) return 0;
    last = tic; player_t *p = &players[consoleplayer]; int n = p->killcount + p->itemcount; if (p->playerstate == PST_DEAD) return 0;
    if (prog) { fprintf(prog, "%ld %d\n", tic, n); fflush(prog); }
    if (tic % every == 0) { char b[600]; snprintf(b, sizeof b, "%s.%ld", f, tic); save_state(b); }
    int was = 0; for (int i = 0; i < nref && ref[i][0] <= tic - lag; i++) was = ref[i][1];
    return n < was - 3;
}
int Bot_Finished(long tic) { if (checkpoint(tic)) return 1;
    { static long at = -1; if (at < 0) { const char *e = getenv("DG_BOT_STOPAT"); at = e ? atol(e) : 0; } if (at && tic >= at && phase == 4 && scur < 0 && !timed_run && players[consoleplayer].mo && players[consoleplayer].mo->z == players[consoleplayer].mo->floorz) return 1; }      // DG_BOT_STOPAT=T: end at T, but not in the middle of a special route
    static int stop_end = -1; if (stop_end < 0) stop_end = getenv("DG_BOT_STOPEND") != NULL; if (stop_end && phase == 4 && gamestate == GS_LEVEL && players[consoleplayer].mo && in_end_room()) { fprintf(stderr, "endroom entered %ld\n", tic); return 1; }
    if (nocheat() && phase == 4 && players[consoleplayer].playerstate == PST_DEAD) { phase = 6; done_tic = tic; } if (nocheat() && phase == 5) return next_level_tic && tic >= next_level_tic + 2; return phase == 6 || phase == 5 && tic > done_tic + 220; }

static char weapon_key(void) { const char *w = getenv("P_WEAPON"); return w ? *w : '4'; }   // 3 shotgun, 4 chaingun, 6 plasma (not in shareware)
static void typestr(long t, const char *s)
{
    for (; *s; s++) { sched_key(t, *s, 2); t += 4; }
    phase_tic = t;
}

// DG_BOT_EVENTS=<file>: which lever moved which sectors, kills and items, for looking at a finished recording
extern int prndindex;
static FILE *evf;     // DG_BOT_EVENTS
// fingerprint of a freshly started level (everything but the player, and the random number position): same value = the level plays the same with the same keys
static unsigned level_sig(void)
{
    unsigned h = 2166136261u + prndindex + leveltime * 256;
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) if (t->function.acp1 == (actionf_p1)P_MobjThinker) { mobj_t *m = (mobj_t *)t; if (m->player) continue; int v[6] = {m->x, m->y, m->tics, m->type, m->lastlook, m->health}; for (int i = 0; i < 6; i++) h = (h ^ (unsigned)v[i]) * 16777619u; }
    return h;
}
static unsigned next_sig; static int next_rnd;
static int owned_mask(player_t *p) { int m = 0; for (int i = 0; i < NUMWEAPONS; i++) m |= (p->weaponowned[i] != 0) << i; return m; }
static void log_events(long tic)
{
    #define f evf
    static int init, lm, lk, li, fresh; static unsigned char mv[4096];
    if (!init) { init = 1; const char *e = getenv("DG_BOT_EVENTS"); if (!e && getenv("DG_BOT_START")) e = "/dev/null"; if (e) f = fopen(e, "w"); }     // the start values are set here too
    if (!f || forked || gamestate != GS_LEVEL || !players[consoleplayer].mo) return;
    player_t *p = &players[consoleplayer]; int px = FI(p->mo->x), py = FI(p->mo->y);
    if (gameepisode * 10 + gamemap != lm) { lm = gameepisode * 10 + gamemap; lk = li = 0; memset(mv, 0, sizeof mv); fprintf(f, "%ld level %d\n", tic, lm); fresh = 1; }
    if (fresh && leveltime >= 1) {      // DG_BOT_START=MAP,HEALTH,ARMOUR: does a recorded level also work when the one before ends differently?
        int sm, sh, sa; const char *e = getenv("DG_BOT_START"); if (e && sscanf(e, "%d,%d,%d", &sm, &sh, &sa) == 3 && sm == lm) { p->health = p->mo->health = sh; p->armorpoints = sa; p->armortype = sa > 100 ? 2 : sa > 0; }
    }
    if (fresh && leveltime >= 1) { fresh = 0; fprintf(f, "%ld start %d sig=%x rnd=%d weapon=%d health=%d armor=%d bullets=%d shells=%d cells=%d rockets=%d refire=%d down=%d%d type=%d owned=%x\n", tic, lm, level_sig(), prndindex, p->readyweapon, p->health, p->armorpoints, p->ammo[am_clip], p->ammo[am_shell], p->ammo[am_cell], p->ammo[am_misl], p->refire, p->attackdown != 0, p->usedown != 0, p->armortype, owned_mask(p)); }
    { static int v = -1; if (v < 0) v = getenv("DG_BOT_EVRND") != NULL; if (v) { int mh = 0, n = 0; for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) if (t->function.acp1 == (actionf_p1)P_MobjThinker) { mobj_t *m = (mobj_t *)t; mh = mh * 31 + (m->x >> 8) + (m->y >> 8) * 7 + m->tics + m->health * 3 * (m != p->mo) + m->reactiontime + m->threshold * 5 + m->movecount * 3; n++; } fprintf(f, "%ld rnd %d lt=%d things=%d hash=%x sprite=%d,%d\n", tic, prndindex, leveltime, n, mh, (int)(p->psprites[0].state - states), p->psprites[0].tics); } }
    { static int low = 999; if (leveltime <= 1) low = 999; if (p->health < low && p->health > 0 && getenv("DG_BOT_EVHP")) { low = p->health; fprintf(f, "%ld low %d\n", tic, low); } }      // lowest health of the level so far
    { static int la[NUMAMMO]; if (getenv("DG_BOT_EVHP") && memcmp(la, p->ammo, sizeof la)) { memcpy(la, p->ammo, sizeof la); fprintf(f, "%ld ammo %d %d %d %d\n", tic, la[am_clip], la[am_shell], la[am_cell], la[am_misl]); } }
    if (p->killcount != lk) { lk = p->killcount; fprintf(f, "%ld kill %d at %d %d\n", tic, lk, px, py); }
    { static int lc; int c = 0; for (int i = 0; i < NUMCARDS; i++) c += p->cards[i]; if (c != lc) { lc = c; fprintf(f, "%ld card %d at %d %d\n", tic, c, px, py); } }
    { static int ws = -2, wc; if (ws == -2) ws = getenv("DG_BOT_WATCH") ? atoi(getenv("DG_BOT_WATCH")) : -1;      // DG_BOT_WATCH=SECTOR: every change of its ceiling, for doors that do not open
      if (ws >= 0 && ws < numsectors && (FI(sectors[ws].ceilingheight) != wc || held[KEY_USE])) { wc = FI(sectors[ws].ceilingheight); vldoor_t *d = sectors[ws].specialdata; fprintf(f, "%ld watch %d ceil=%d dir=%d use=%d at %d %d ang=%d\n", tic, ws, wc, d ? d->direction : 9, held[KEY_USE], px, py, (int)(p->mo->angle / 11930465.0)); } }
    if (tic % 35 == 0) fprintf(f, "%ld pos %d %d %d %d\n", tic, px, py, p->health, p->armorpoints);
    if (p->itemcount != li) { li = p->itemcount; fprintf(f, "%ld item %d at %d %d\n", tic, li, px, py); }
    for (int i = 0; i < numsectors && i < 4096; i++) {
        int m = sectors[i].specialdata != NULL;
        if (m && !mv[i] && sectors[i].tag) {
            int bl = -1; double bd = 1e9;
            for (int k = 0; k < numlines; k++) if (lines[k].tag == sectors[i].tag) { double x = (FI(lines[k].v1->x) + FI(lines[k].v2->x)) / 2.0 - px, y = (FI(lines[k].v1->y) + FI(lines[k].v2->y)) / 2.0 - py; if (hypot(x, y) < bd) { bd = hypot(x, y); bl = k; } }
            fprintf(f, "%ld line %d d=%.0f moves sector %d tag %d at %d %d\n", tic, bl, bd, i, sectors[i].tag, px, py);
        }
        mv[i] = m;
    }
    fflush(f);
    #undef f
}
// what a replayed recording has done in this level: levers the player used or crossed, items stood on and the way walked; the bot goes on from there
static unsigned char rep_line[8192];
static struct { int x, y, type; long full; } rep_touch[600]; static int nrep_touch;      // full: when it was last refused
static int seg_cross(double ax, double ay, double bx, double by, const line_t *l)
{
    double cx = l->v1->x / 65536.0, cy = l->v1->y / 65536.0, dx = l->v2->x / 65536.0, dy = l->v2->y / 65536.0;
    double s1 = (dx - cx) * (ay - cy) - (dy - cy) * (ax - cx), s2 = (dx - cx) * (by - cy) - (dy - cy) * (bx - cx);
    double s3 = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax), s4 = (bx - ax) * (dy - ay) - (by - ay) * (dx - ax);
    return (s1 > 0) != (s2 > 0) && (s3 > 0) != (s4 > 0);
}
static int line_moves(const line_t *l)      // something this line controls is moving
{
    if (!l->tag) return l->backsector && l->backsector->specialdata;
    for (int i = 0; i < numsectors; i++) if (sectors[i].tag == l->tag && sectors[i].specialdata) return 1;
    return 0;
}
static void watch_replay(long tic)
{
    static int lm, use0; static short sp0[8192]; static double x0, y0; if (gamestate != GS_LEVEL || !players[consoleplayer].mo) return;
    mobj_t *mo = players[consoleplayer].mo; double x = mo->x / 65536.0, y = mo->y / 65536.0; int use = players[consoleplayer].usedown != 0;
    if (!trail) trail = malloc(sizeof *trail * 100000);
    if (gameepisode * 10 + gamemap != lm) {
        lm = gameepisode * 10 + gamemap; memset(rep_line, 0, sizeof rep_line); ntrail = nrep_touch = 0; x0 = x; y0 = y; use0 = use;
        for (int k = 0; k < numlines && k < 8192; k++) sp0[k] = lines[k].special;
    }
    if (leveltime % 4 == 0 && ntrail < 100000) { trail[ntrail][0] = FI(mo->x); trail[ntrail++][1] = FI(mo->y); }
    // the specials of the tic before: a lever that works once has lost its own by now. Using reaches 64 units from where the tic began, shots go further
    int walked = (x != x0 || y != y0) && hypot(x - x0, y - y0) < 60, used = use && !use0, shot = players[consoleplayer].attackdown != 0; double a = BAM2DEG(mo->angle) * M_PI / 180, ca = cos(a), sa = sin(a);
    if (walked || used || shot) for (int k = 0; k < numlines && k < 8192; k++) {
        int sp = sp0[k]; if (!sp || rep_line[k]) continue;
        int gun = sp == 24 || sp == 46 || sp == 47, push = use_spec(sp) || manual_door(sp);
        if (((gun && shot && seg_cross(x0, y0, x0 + ca * 2048, y0 + sa * 2048, &lines[k])) || (!gun && push && used && seg_cross(x0, y0, x0 + ca * 64, y0 + sa * 64, &lines[k])) || (!gun && !push && walked && seg_cross(x0, y0, x, y, &lines[k]))) && line_moves(&lines[k])) rep_line[k] = 1;
    }
    for (int k = 0; k < numlines && k < 8192; k++) sp0[k] = lines[k].special;
    x0 = x; y0 = y; use0 = use;
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {      // the same test as in bot_play
        if (t->function.acp1 != (actionf_p1)P_MobjThinker) continue;
        mobj_t *m = (mobj_t *)t; int ix = FI(m->x), iy = FI(m->y), dz = FI(m->z) - FI(mo->z); if (!(m->flags & MF_SPECIAL) || fabs(ix - x) >= 34 || fabs(iy - y) >= 34 || dz > 56 || dz < -8) continue;
        int k = 0; while (k < nrep_touch && !(rep_touch[k].x == ix && rep_touch[k].y == iy && rep_touch[k].type == (int)m->type)) k++;
        if (k == nrep_touch) { if (k == 600) continue; rep_touch[k].x = ix; rep_touch[k].y = iy; rep_touch[k].type = m->type; rep_touch[k].full = 0; nrep_touch++; }
        if (fabs(ix - x) < 30 && fabs(iy - y) < 30) rep_touch[k].full = tic;
    }
}
// distance of x,y from the way walked between two points of the trail (4 tics apart, up to 68 units)
static double trail_dist(int k, int x, int y)
{
    double ax = trail[k][0], ay = trail[k][1], dx = 0, dy = 0, u = 0;
    if (k + 1 < ntrail) { dx = trail[k + 1][0] - ax; dy = trail[k + 1][1] - ay; if (hypot(dx, dy) > 120) dx = dy = 0; }      // teleported
    if (dx || dy) { u = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy); u = u < 0 ? 0 : u > 1 ? 1 : u; }
    return hypot(ax + u * dx - x, ay + u * dy - y);
}
static void after_replay(void)
{
    if (getenv("DG_BOT_STATEIN") || !ntrail) return;
    if (!plan_loaded) { rebuild(); plan_pick(cell_of(FI(players[consoleplayer].mo->x), FI(players[consoleplayer].mo->y)), 0); goal_kind = G_NONE; }
    for (int i = 0; i < numlines && i < 8192; i++) if (rep_line[i]) line_tried[i] = 1;
    for (int i = 0; i < ntimed; i++) if (timed[i].line >= 0 && timed[i].line < 8192 && rep_line[timed[i].line]) timed[i].done = 1;
    for (int k = 0; k < nrep_touch; k++) for (int i = 0; i < nitems; i++) if (items[i].x == rep_touch[k].x && items[i].y == rep_touch[k].y && items[i].type == rep_touch[k].type) { touched[i] = 1; if (rep_touch[k].full) item_later[i] = rep_touch[k].full + 700; }
    for (int i = 0; i < nsteps; i++) {      // a special route is done when every point of it was walked (and its end, even when it is run to: two may begin alike)
        int pts = 0, was = 0, end = -1;
        for (int o = 0; o < steps[i].n; o++) if (steps[i].op[o].op == 'g' || steps[i].op[o].op == 'r') end = o;
        for (int o = 0; o < steps[i].n; o++) if (steps[i].op[o].op == 'g' || o == end) { pts++; for (int k = ntrail > 100 ? ntrail - 100 : 0; k < ntrail; k++) if (trail_dist(k, steps[i].op[o].a, steps[i].op[o].b) < 40) { was++; break; } }
        if (pts && was == pts) steps[i].done = 1;
    }
}
// DG_BOT_ENDS=T,COUNT,SPAN,JOBS,A,B with DG_BOT_ENDSOUT=<file>: at tic T split into COUNT processes that end the level in different ways (fire from
// some tic within SPAN on, for a while, every other one with weapon key A and back to B), one line each: T,N[,A,B] next sig weapon ...
static int item_accepted(int i);
static void fork_ends(long tic)
{
    static int init, t0, count, span, jobs; static char wa, wb;
    if (!init) { init = 1; const char *e = getenv("DG_BOT_ENDS"); if (e) sscanf(e, "%d,%d,%d,%d,%c,%c", &t0, &count, &span, &jobs, &wa, &wb); }
    if (!count || forked || (phase != 4 && phase != 8) || tic != t0) return;
    if (outf) fflush(outf); if (botlog) fflush(botlog); fflush(stderr); fflush(stdout);
    unsigned r = 12345; int active = 0;
    for (int i = 0; i < count; i++) {
        r = r * 1103515245u + 12345u; int a = (r >> 8) % span; r = r * 1103515245u + 12345u; int n = 1 + (r >> 8) % (span - a + 10);
        if (active >= jobs) { wait(NULL); active--; }
        pid_t p = fork();
        if (p < 0) { perror("fork"); break; }
        if (p) { active++; continue; }
        forked = 1; sh_a = (int)tic + 1 + a; sh_n = n; if (wa && i & 1) { sh_w1 = wa; sh_w2 = wb; }
        outf = botlog = NULL;
        for (int fd = 3; fd < 64; fd++) {       // the WAD: an own file position for every process
            char l[64], path[600]; snprintf(l, sizeof l, "/proc/self/fd/%d", fd); ssize_t k = readlink(l, path, sizeof path - 1); if (k <= 4) continue; path[k] = 0;
            if (strcasecmp(path + k - 4, ".wad")) continue;
            off_t o = lseek(fd, 0, SEEK_CUR); int q = open(path, O_RDONLY); if (q < 0) _exit(1); lseek(q, o, SEEK_SET); dup2(q, fd); close(q);
        }
        return;
    }
    while (wait(NULL) > 0) ;
    _exit(0);
}
static void forked_report(void)
{
    int owed = 0; if (phase == 4) for (int i = 0; i < nitems; i++) if (!items[i].done && !items[i].extra && item_accepted(i) == 1) owed++;
    char b[400], w[8] = ""; if (sh_w1) snprintf(w, sizeof w, ",%c,%c", sh_w1, sh_w2);
    int n = snprintf(b, sizeof b, "shoot=%d,%d%s result=%s next=%ld sig=%x rw=%d health=%d armor=%d bullets=%d shells=%d cells=%d rockets=%d owed=%d\n", sh_a, sh_n, w, phase == 5 ? "exit" : "no", next_level_tic, next_sig, players[consoleplayer].readyweapon, end_health, end_armor, end_ammo[am_clip], end_ammo[am_shell], end_ammo[am_cell], end_ammo[am_misl], owed);
    int fd = open(getenv("DG_BOT_ENDSOUT"), O_WRONLY | O_APPEND | O_CREAT, 0644); if (fd >= 0) { if (write(fd, b, n) != n) {} close(fd); }
    _exit(0);
}
// the endings of a replay: the recorded way to the exit with other shots; report as soon as the next level has started
static void forked_replay(long tic)
{
    static int lm; int m = gameepisode * 10 + gamemap; if (!lm) lm = m;
    if (gamestate != GS_LEVEL || m == lm || leveltime < 1) return;
    player_t *p = &players[consoleplayer]; next_level_tic = tic; next_sig = level_sig(); phase = 5;
    end_health = p->health; end_armor = p->armorpoints; for (int i = 0; i < NUMAMMO; i++) end_ammo[i] = p->ammo[i];
    forked_report();
}
// DG_BOT_NET=<file> with DG_BOT_NETOUT=<file>: measure the level for a route while a recording plays (DG_BOT_REPLAY). The file: "s T" start of the level,
// "l LINE" a lever, "t T" (ascending) look what can be reached from here; with the walking distances between all points known so far; after the last one the program ends.
static void measure_net(long tic)
{
    static int init, nt, np, inited; static long s0, ts[600]; static struct { char k; int a, x, y, z, id; } pt[900]; static FILE *o; static int li[200], nl;
    if (!init) {
        init = 1; const char *e = getenv("DG_BOT_NET"), *q = getenv("DG_BOT_NETOUT"); FILE *f = e && q ? fopen(e, "r") : NULL; char k; long v;
        if (f) { while (fscanf(f, " %c %ld", &k, &v) == 2) { if (k == 's') s0 = v; else if (k == 'l' && nl < 200) li[nl++] = v; else if (k == 't' && nt < 600) ts[nt++] = v; } fclose(f); o = fopen(q, "w"); }
    }
    if (!o || gamestate != GS_LEVEL || !players[consoleplayer].mo || tic < s0) return;
    if (!np) {
        for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) if (t->function.acp1 == (actionf_p1)P_MobjThinker) {
            mobj_t *m = (mobj_t *)t; char k = (m->flags & MF_COUNTKILL) ? 'm' : (m->flags & MF_COUNTITEM) ? 'i' : (m->flags & MF_SPECIAL) ? 'u' : 0;
            if (k && np < 650) { pt[np].k = k; pt[np].a = m->type; pt[np].x = FI(m->x); pt[np].y = FI(m->y); pt[np].z = FI(m->z); pt[np++].id = m->sprite; }
        }
        for (int i = 0; i < nl; i++) { pt[np].k = 'l'; pt[np].a = lines[li[i]].special; pt[np].id = li[i]; pt[np].x = (FI(lines[li[i]].v1->x) + FI(lines[li[i]].v2->x)) / 2; pt[np].y = (FI(lines[li[i]].v1->y) + FI(lines[li[i]].v2->y)) / 2; np++; }
        for (int i = 0; i < numlines && np < 900; i++) if (lines[i].special == 11 || lines[i].special == 51 || lines[i].special == 52 || lines[i].special == 124) { pt[np].k = 'x'; pt[np].a = lines[i].special; pt[np].id = i; pt[np].x = (FI(lines[i].v1->x) + FI(lines[i].v2->x)) / 2; pt[np].y = (FI(lines[i].v1->y) + FI(lines[i].v2->y)) / 2; np++; }
        for (int i = 0; i < np; i++) fprintf(o, "P %d %c %d %d %d %d %d\n", i, pt[i].k, pt[i].a, pt[i].x, pt[i].y, pt[i].z, pt[i].id);
    }
    int last = -1; for (int i = 0; i < nt; i++) if (ts[i] == tic) last = i;
    if (last < 0) return;
    if (!inited) { inited = 1; level_init(); level_start_scan(); }
    cur_tic = tic; static int cell[900]; double fx, fy; int st = cell_of(FI(players[consoleplayer].mo->x), FI(players[consoleplayer].mo->y));
    #define NETCELL(i) (pt[i].k == 'l' || pt[i].k == 'x' ? stand_cell_for_line(&lines[pt[i].id], &fx, &fy) : pt[i].k == 'm' ? best_cell_near(pt[i].x, pt[i].y, 56) : best_cell_item(pt[i].x, pt[i].y, pt[i].z))
    grid_gen++; rebuild(); okc[st] = 1; pass_mode = 1;
    for (int dr = 0; dr < 2; dr++) {
        allow_drop = dr; dijkstra(st); fprintf(o, "R %ld %d", tic, dr);
        for (int i = 0; i < np; i++) { int c = NETCELL(i); if (c >= 0 && dist[c] < (1 << 30)) { cell[i] = c + 1; fprintf(o, " %d:%d", i, dist[c]); } }      // the cell stays known when there is no way back to it
        fprintf(o, "\n");
    }
    if (last == nt - 1 || last % (nt / 12 + 1) == 0) for (int i = 0; i < np; i++) if (cell[i]) {       // about 12 times
        if (pt[i].k == 'u' && !is_key(pt[i].id)) { int q = pt[i].id; if (is_health(q) ? q != SPR_SOUL : q == SPR_CLIP || q == SPR_AMMO || q == SPR_SHEL || q == SPR_SBOX || q == SPR_ROCK || q == SPR_BROK || q == SPR_CELL || q == SPR_CELP) continue; }
        int from = cell[i] - 1; okc[from] = 1; dijkstra(from); fprintf(o, "D %d", i);
        for (int j = 0; j < np; j++) { int c = NETCELL(j); if (c >= 0 && dist[c] < (1 << 30)) fprintf(o, " %d:%d", j, dist[c]); }
        fprintf(o, "\n");
    }
    if (last == nt - 1) { fclose(o); exit(0); }
}
static void bot_tick(long tic)
{
    measure_net(tic);
    if (forked && phase == 8) forked_replay(tic);
    log_events(tic);
    if (phase == 8) watch_replay(tic);
    { static int first = 1; if (first) { first = 0; const char *e = getenv("DG_BOT_SHOOT"); if (e) sscanf(e, "%d,%d,%c,%c", &sh_a, &sh_n, &sh_w1, &sh_w2); }
      fork_ends(tic);
      if (sh_n && sh_w1 && (phase == 4 || phase == 8) && (tic == sh_a || tic == sh_a + sh_n)) { ns = si = 0; sched_key(tic, tic == sh_a ? sh_w1 : sh_w2, 3); }      // DG_BOT_SHOOT=T,N[,A,B]: from tic T on fire for N tics, with weapon key A, then back to B (moves the random number position)
      int on = sh_n && gamestate == GS_LEVEL && (phase == 4 || phase == 8) && tic >= sh_a && tic < sh_a + sh_n; if (on) { shooting = 1; emit(tic, 1, KEY_FIRE); } else if (shooting) { shooting = 0; emit(tic, 0, KEY_FIRE); } }
    static int started;
    if (!started) {
        started = 1;
        const char *o = getenv("DG_BOTOUT"); if (o) outf = fopen(o, "w");
        const char *l = getenv("DG_BOTLOG"); if (l) botlog = fopen(l, "w");
        const char *m = getenv("DG_BOT_MAP"); if (m) map_target = atoi(m);
        sched_key(40, KEY_ENTER, 2); sched_key(60, KEY_ENTER, 2); sched_key(80, KEY_ENTER, 2); sched_key(100, KEY_ENTER, 2);
        { const char *ep = getenv("DG_BOT_EPISODE"); if (ep && atoi(ep) > 1) { ns = 0; sched_key(40, KEY_ENTER, 2); sched_key(60, KEY_ENTER, 2); sched_key(68, KEY_DOWNARROW, 2); if (atoi(ep) > 2) sched_key(74, KEY_DOWNARROW, 2); sched_key(80, KEY_ENTER, 2); sched_key(100, KEY_ENTER, 2); } }      // choose the episode
        if (getenv("DG_WARP")) ns = si = 0;      // no menu: the game starts on the map
        phase = 0;
        const char *rp = getenv("DG_BOT_REPLAY"); const char *rf = getenv("DG_BOT_FROM");
        if (rp && rf) { load_replay(rp, atol(rf)); phase = 8; ns = si = 0; }
        const char *du = getenv("DG_BOT_DUMP"); if (du) dump_at = atol(du);
        const char *vb = getenv("DG_BOT_VERB"); if (vb) verb_from = atol(vb);
    }
    { player_t *p = &players[consoleplayer]; static int lm; if (gamestate == GS_LEVEL && gameepisode * 10 + gamemap != lm) { lm = gameepisode * 10 + gamemap; all_done_tic = 0; }
      if (gamestate == GS_LEVEL && !all_done_tic && leveltime > 5 && p->killcount >= totalkills && p->itemcount >= totalitems) all_done_tic = tic; }
    if (phase == 8) {
        while (irep < nrep && rep[irep].tic <= tic) { held[rep[irep].key] = !rep[irep].pressed; emit(rep[irep].tic, rep[irep].pressed, rep[irep].key); irep++; }      // every event, as the game gets it: loading a level releases all keys, held[] does not know that
        if (tic >= rep_until) phase = 4;
    }
    while (si < ns && sched[si].tic <= tic) { emit(tic, sched[si].pressed, sched[si].key); si++; }
    switch (phase) {
    case 0:     // new game started: go to the target map first (idclev resets cheats)
        if ((tic > 110 || getenv("DG_WARP")) && gamestate == GS_LEVEL && leveltime >= 5) {
            if (nocheat()) { phase = 4; level_t0 = tic; }
            else if (map_target == 11) { { char seq[16] = "iddqdidkfa"; if (fast_mode()) seq[10] = weapon_key(); typestr(tic + 2, seq); } phase = 7; }
            else {
                char b[16]; snprintf(b, sizeof b, "idclev%d%d", map_target / 10, map_target % 10);
                typestr(tic + 2, b); phase = 3;
            }
        }
        break;
    case 3:
        if (tic > phase_tic + 10 && gamestate == GS_LEVEL && leveltime >= 5 && gameepisode == map_target / 10 && gamemap == map_target % 10) {
            { char seq[16] = "iddqdidkfa"; if (fast_mode()) seq[10] = weapon_key(); typestr(tic + 2, seq); } phase = 7;
        }
        break;
    case 7:
        if (tic > phase_tic + 6) { phase = 4; level_t0 = tic; }
        break;
    }
    if (phase == 4 && fast_mode() && !nocheat() && gamestate == GS_LEVEL && players[consoleplayer].mo) {   // out of ammo: type idkfa again, standing still
        static long busy = -1; player_t *pl = &players[consoleplayer]; ammotype_t am = weaponinfo[pl->readyweapon].ammo;
        if (tic < busy) return;
        if (scur < 0 && !timed_run && am != am_noammo && pl->ammo[am] < 12 && si >= ns) {
            release_all(tic); ns = si = 0; long t = tic + 3; char seq[8] = "idkfa4"; seq[5] = weapon_key(); for (const char *c = seq; *c; c++, t += 4) sched_key(t, *c, 2); busy = t + 1; return;
        }
    }
    if (phase == 5 && nocheat() && !next_level_tic) {     // skip the statistics screens
        if (gamestate == GS_LEVEL && leveltime >= 1) { release_all(tic); next_level_tic = tic; next_sig = level_sig(); next_rnd = prndindex; }
        else if (gamestate == GS_FINALE && (!is_d2() || gamemap == 30)) next_level_tic = tic;
        else if (tic - done_tic > 20) emit(tic, (tic / 6) & 1, KEY_USE);
    }
    if (phase == 4) {
        static int inited;
        if (!inited) {
            // first play tic: scan the level
            level_init(); level_start_scan(); cur_tic = tic; load_state(); after_replay(); for (int k = '1'; k <= '9'; k++) emit(tic, 0, k); inited = 1;      // (a weapon key that was down where the replay was cut would stay down and undo every weapon change)
            next_plan = 0; goal_kind = G_NONE; lastpos_tic = tic;
            if (getenv("DG_BOT_PROBE")) {
                int x0, x1, y, st; sscanf(getenv("DG_BOT_PROBE"), "%d,%d,%d,%d", &x0, &x1, &y, &st);
                rebuild();
                for (int x = x0; x <= x1; x += st) {
                    sector_t *sc = sector_at(x, y); int c = cell_of(x, y);
                    fprintf(stderr, "probe x=%d y=%d sec=%d f=%d c=%d | cell ok=%d blk=%d solid=%d near=%d flr=%d ledge=%d door=%d\n", x, y, (int)(sc - sectors), FI(sc->floorheight), FI(sc->ceilingheight), okc[c], blk[c], solidc[c], nearw[c], flr[c], ledge[c], doorc[c]);
                }
            }
            fprintf(stderr, "bot: E%dM%d grid %dx%d items=%d enemies=%d\n", gameepisode, gamemap, gw, gh, nitems, enemies_total);
        }
        bot_play(tic);
    }
}

int Bot_GetKey(long now_tic, int *pressed, unsigned char *key)
{
    if (now_tic != last_tic) { last_tic = now_tic; bot_tick(now_tic); }
    if (qh != qt) { ev_t e = q[qh++ & 4095]; *pressed = e.pressed; *key = (unsigned char)e.key; return 1; }
    return 0;
}

// the bot's memory (used lines, finished manoeuvres, refused items) goes with a checkpoint: DG_BOT_STATEOUT / DG_BOT_STATEIN
static void save_state(const char *f)
{
    FILE *o = f ? fopen(f, "w") : NULL; if (!o) return;
    for (int i = 0; i < numlines && i < 8192; i++) if (line_tried[i]) fprintf(o, "L %d 0 0\n", i);
    for (int i = 0; i < nsteps; i++) fprintf(o, "S %d %d %d\n", i, steps[i].done, steps[i].tries);
    for (int i = 0; i < nsteps && i < 64; i++) if (sp_step[i]) fprintf(o, "N %d %d 0\n", i, sp_step[i]);
    for (int i = 0; i < ntimed; i++) fprintf(o, "T %d %d %d\n", i, timed[i].done, timed[i].tries);
    for (int i = 0; i < nitems; i++) if (!items[i].done && item_later[i]) fprintf(o, "I %d %d %d\n", items[i].x, items[i].y, items[i].type);
    for (int i = 0; i < nitems; i++) if (!items[i].done && (sp_item[i] || tried[i])) { fprintf(o, "P %d %d %d\n", items[i].x, items[i].y, items[i].type); fprintf(o, "Q %d %d 0\n", tried[i] ? 9999 : sp_item[i], 0); }
    for (int i = 0; i < nmons; i++) if (mon_alive(mons[i].mo) && (mons[i].fails || sp_mon[i])) fprintf(o, "K %d %d %d\nk %d 0 0\n", FI(mons[i].mo->x), FI(mons[i].mo->y), mons[i].fails, sp_mon[i]);
    for (int i = 0; i < numlines && i < 8192; i++) if (sp_line[i]) fprintf(o, "M %d %d 0\n", i, sp_line[i]);
    for (int i = 0; i < nitems; i++) if (touched[i] && !items[i].done) fprintf(o, "U %d %d %d\n", items[i].x, items[i].y, items[i].type);
    fclose(o);
}
static void load_state(void)
{
    const char *f = getenv("DG_BOT_STATEIN"); FILE *o = f ? fopen(f, "r") : NULL; if (!o) return;
    if (!plan_loaded) { rebuild(); plan_pick(cell_of(FI(players[consoleplayer].mo->x), FI(players[consoleplayer].mo->y)), 0); goal_kind = G_NONE; }
    char k; int a, b, c, pi = -1, km = -1;
    while (fscanf(o, " %c %d %d %d", &k, &a, &b, &c) == 4) {
        if (k == 'L' && a < 8192) line_tried[a] = 1;
        else if (k == 'S' && a < nsteps) { steps[a].done = b; steps[a].tries = c; }
        else if (k == 'T' && a < ntimed) { timed[a].done = b; timed[a].tries = c; }
        else if (k == 'K') { km = -1; for (int i = 0; i < nmons; i++) if (mon_alive(mons[i].mo) && abs(FI(mons[i].mo->x) - a) < 24 && abs(FI(mons[i].mo->y) - b) < 24) { km = i; mons[i].fails = c; break; } }
        else if (k == 'k' && km >= 0 && km < 512) sp_mon[km] = a;
        else if (k == 'N' && a < 64) sp_step[a] = b;
        else if (k == 'M' && a < 8192) sp_line[a] = b;
        else if (k == 'U') { for (int i = 0; i < nitems; i++) if (items[i].x == a && items[i].y == b && items[i].type == c) touched[i] = 1; }
        else if (k == 'P') { pi = -1; for (int i = 0; i < nitems; i++) if (items[i].x == a && items[i].y == b && items[i].type == c) pi = i; }
        else if (k == 'Q' && pi >= 0) { if (a == 9999) tried[pi] = 1; else sp_item[pi] = a; }
        else if (k == 'I') { for (int i = 0; i < nitems; i++) if (items[i].x == a && items[i].y == b && items[i].type == c) item_later[i] = cur_tic + 1; }
    }
    fclose(o);
}
static void note_end(void)
{
    player_t *p = &players[consoleplayer]; end_health = p->health; end_armor = p->armorpoints; end_kills = p->killcount; end_tkills = totalkills; end_items = p->itemcount; end_titems = totalitems; end_secrets = p->secretcount;
    for (int i = 0; i < NUMAMMO; i++) end_ammo[i] = p->ammo[i];
    for (int i = 0; i < NUMWEAPONS; i++) end_weapons |= p->weaponowned[i] << i;
}
void Bot_Summary(void)
{
    if (forked) forked_report();
    if (evf && gamestate == GS_LEVEL && players[consoleplayer].mo) fprintf(evf, "%ld stop %d %d\n", (long)gametic, FI(players[consoleplayer].mo->x), FI(players[consoleplayer].mo->y));
    int got = 0, all = 0; for (int i = 0; i < nitems; i++) if (!items[i].extra) { got += items[i].done; all++; }
    player_t *p = &players[consoleplayer];
    fprintf(stderr, "bot: phase=%d done_tic=%ld items %d/%d kills=%d/%d secrets=%d health=%d counted-items=%d/%d\n", phase, done_tic, got, all, p->killcount, totalkills, p->secretcount, p->health, p->itemcount, totalitems);
    for (int i = 0; i < nmons; i++) if (mon_alive(mons[i].mo)) fprintf(stderr, "  alive type=%d at %d,%d z=%d hp=%d\n", mons[i].mo->type, FI(mons[i].mo->x), FI(mons[i].mo->y), FI(mons[i].mo->z), mons[i].mo->health);
    if (brain_hp() >= 0) fprintf(stderr, "  brain hp=%d\n", brain_hp());
    for (int i = 0; i < nitems; i++) if (!items[i].done && !items[i].extra) fprintf(stderr, "  missed item type=%d at %d,%d\n", items[i].type, items[i].x, items[i].y);
    if (nocheat()) {
        if (phase != 5) { note_end(); save_state(getenv("DG_BOT_STATEOUT")); }
        int mhp = 0; for (int i = 0; i < nmons; i++) if (mon_alive(mons[i].mo)) mhp += mons[i].mo->health;
        int untouched = 0; for (int i = 0; i < nitems; i++) untouched += !items[i].done && !items[i].extra && !touched[i];
        fprintf(stderr, "nc: untouched=%d endroom=%d mhp=%d result=%s exit=%ld next=%ld health=%d armor=%d bullets=%d shells=%d cells=%d rockets=%d weapons=%x kills=%d/%d items=%d/%d secrets=%d map=%d%d sig=%x rnd=%d rw=%d\n", untouched, phase == 4 && in_end_room(), mhp, phase == 5 ? "exit" : phase == 6 ? "dead" : "timeout",
                done_tic, next_level_tic, end_health, end_armor, end_ammo[am_clip], end_ammo[am_shell], end_ammo[am_cell], end_ammo[am_misl], end_weapons, end_kills, end_tkills, end_items, end_titems, end_secrets, gameepisode, gamemap, next_sig, next_rnd, players[consoleplayer].readyweapon);
        if (nroute && phase == 4 && getenv("DG_BOT_LEFT") && p->mo) {       // what is left of the route and how far it is from here
            int st = cell_of(FI(p->mo->x), FI(p->mo->y)); refresh_items(); rebuild(); okc[st] = 1; pass_mode = 1; allow_drop = 1; dijkstra(st); double fx, fy; fprintf(stderr, "route:");
            for (int r = 0; r < nroute; r++) {
                int a = route[r].a, b = route[r].b, c = -1, left = 0;
                if (route[r].kind == 'i') { for (int i = 0; i < nitems; i++) if (!items[i].done && !items[i].extra && abs(items[i].x - a) < 8 && abs(items[i].y - b) < 8 && (item_wanted(i) || (is_d2() && !touched[i]))) { left = 1; c = best_cell_item(items[i].x, items[i].y, items[i].z); } }
                else if (route[r].kind == 'l') { if (a < numlines && a < 8192 && !line_tried[a] && lines[a].special) { left = 1; c = stand_cell_for_line(&lines[a], &fx, &fy); } }
                else if (route[r].kind == 'm') { for (int i = 0; i < nmons; i++) if (mon_alive(mons[i].mo) && mons[i].mo->spawnpoint.x == a && mons[i].mo->spawnpoint.y == b) { left = 1; c = best_cell_near(FI(mons[i].mo->x), FI(mons[i].mo->y), 56); } }
                else if (route[r].kind == 'k') { if (a < nsteps && !steps[a].done) { left = 1; c = best_cell_near(steps[a].x, steps[a].y, 16); } }
                if (left) fprintf(stderr, " %d:%d", r, c >= 0 && dist[c] < (1 << 30) ? dist[c] : -1);
            }
            fprintf(stderr, "\n");
        }
        for (int i = 0; i < nitems; i++) if (!items[i].done && !items[i].extra) fprintf(stderr, "left item type=%d spr=%d at %d,%d owed=%d touched=%d z=%d\n", items[i].type, items[i].spr, items[i].x, items[i].y, item_accepted(i), touched[i], items[i].z);
    }
    if (outf) fclose(outf);
    if (botlog) fclose(botlog);
}
