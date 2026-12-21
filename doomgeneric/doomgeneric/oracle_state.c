// Game-state hash for the oracle. Hashes everything that should evolve
// identically in any faithful port: RNG index, level time, every mobj and the
// console player. Not part of the game itself.

#include <stdint.h>

#include "doomstat.h"
#include "d_player.h"
#include "info.h"
#include "m_random.h"
#include "p_local.h"
#include "p_mobj.h"

extern int prndindex;
extern int rndindex;
extern thinker_t thinkercap;

static uint64_t h;

static void mix(uint32_t v)
{
    for (int i = 0; i < 4; i++) {
        h ^= (v >> (8 * i)) & 0xff;
        h *= 1099511628211ULL;
    }
}

uint64_t Oracle_StateHash(void)
{
    h = 1469598103934665603ULL;
    mix(gamestate);
    mix(gamemap);
    mix(gameepisode);
    mix(leveltime);
    mix(prndindex);
    mix(rndindex);

    if (gamestate != GS_LEVEL)
        return h;

    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next) {
        if (t->function.acp1 != (actionf_p1)P_MobjThinker)
            continue;
        mobj_t *m = (mobj_t *)t;
        mix(m->x);
        mix(m->y);
        mix(m->z);
        mix(m->angle);
        mix(m->momx);
        mix(m->momy);
        mix(m->momz);
        mix(m->type);
        mix(m->health);
        mix(m->flags);
        mix(m->state - states);
        mix(m->tics);
        mix(m->movedir);
        mix(m->movecount);
        mix(m->reactiontime);
    }

    for (int i = 0; i < MAXPLAYERS; i++) {
        if (!playeringame[i])
            continue;
        player_t *p = &players[i];
        mix(p->playerstate);
        mix(p->health);
        mix(p->armorpoints);
        mix(p->armortype);
        mix(p->readyweapon);
        mix(p->pendingweapon);
        mix(p->killcount);
        mix(p->itemcount);
        mix(p->secretcount);
        mix(p->damagecount);
        mix(p->bonuscount);
        for (int j = 0; j < NUMAMMO; j++)
            mix(p->ammo[j]);
        for (int j = 0; j < NUMWEAPONS; j++)
            mix(p->weaponowned[j]);
        for (int j = 0; j < NUMPOWERS; j++)
            mix(p->powers[j]);
        for (int j = 0; j < NUMCARDS; j++)
            mix(p->cards[j]);
    }
    return h;
}

// Writes a line whenever something the oracle scenario cares about happens:
// map change, player damage, kills, death. Called once per rendered frame.
#include <stdio.h>

void Oracle_LogEvents(FILE *f)
{
    static int last_map = -1, last_ep = -1, last_health = -1, last_kills = -1;
    static int last_state = -1;
    if (gamestate != GS_LEVEL) {
        last_health = last_kills = -1;
        return;
    }
    player_t *p = &players[consoleplayer];
    if (gameepisode != last_ep || gamemap != last_map) {
        fprintf(f, "%d map E%dM%d\n", gametic, gameepisode, gamemap);
        last_ep = gameepisode;
        last_map = gamemap;
        last_health = last_kills = -1;
    }
    if (last_health >= 0 && p->health < last_health)
        fprintf(f, "%d damage %d -> %d\n", gametic, last_health, p->health);
    if (last_kills >= 0 && p->killcount > last_kills)
        fprintf(f, "%d kills %d\n", gametic, p->killcount);
    if (p->playerstate != last_state && p->playerstate == PST_DEAD)
        fprintf(f, "%d dead\n", gametic);
    last_state = p->playerstate;
    last_health = p->health;
    last_kills = p->killcount;
}

// Debugging aid for scenario authoring (DG_POS): console player position, angle,
// health, kills, weapon and ammo-less summary, once per rendered frame.
void Oracle_LogPos(FILE *f)
{
    if (gamestate != GS_LEVEL)
        return;
    player_t *p = &players[consoleplayer];
    if (!p->mo)
        return;
    fprintf(f, "%d %d %d %u %d %d %d %d\n", gametic, p->mo->x >> 16, p->mo->y >> 16,
            (unsigned)p->mo->angle, p->health, p->killcount, p->itemcount, p->secretcount);
}
