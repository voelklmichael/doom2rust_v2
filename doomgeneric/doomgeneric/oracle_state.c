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
