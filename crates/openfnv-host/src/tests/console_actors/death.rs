//! Console essential, death and god-mode handler tests.

use super::*;

#[test]
fn console_essential_and_death_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "isessential", "IsEssential = 0");
        ok_line(host, "isactorrefessential", "IsActorRefEssential = 0");
        ok_empty(host, "setessential TestActor 1");
        ok_line(host, "isessential", "IsEssential = 1");
        ok_line(host, "isactorrefessential", "IsActorRefEssential = 0");
        ok_empty(host, "setessential TestActor 0");
        ok_line(host, "isessential", "IsEssential = 0");
        ok_empty(host, "setactorrefessential 1");
        ok_line(host, "isessential", "IsEssential = 1");
        ok_line(host, "isactorrefessential", "IsActorRefEssential = 1");
        ok_empty(host, "setactorrefessential 0");
        ok_line(host, "isessential", "IsEssential = 0");
        ok_line(host, "isactorrefessential", "IsActorRefEssential = 0");
        ok_line(host, "getdead", "GetDead = 0");
        ok_empty(host, "kill player");
        ok_line(host, "getdead", "GetDead = 1");
        ok_line(host, "getdeadcount TestActor", "GetDeadCount = 1");
        ok_line(host, "getcauseofdeath", "GetCauseofDeath = 0");
        ok_empty(host, "resurrect");
        ok_line(host, "getdead", "GetDead = 0");
    });
}

#[test]
fn console_killer_queries_and_kill_all_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_empty(host, "kill player");
        ok_line(host, "iskiller player", "IsKiller = 1");
        ok_line(host, "iskiller 01000904", "IsKiller = 0");
        ok_line(host, "iskillerobject TestFaction", "IsKillerObject = 0");
    });

    with_actor(|host| {
        select_actor(host);
        ok_empty(host, "killallactors");
        ok_line(host, "getdead", "GetDead = 1");
    });
}

#[test]
fn console_god_mode_blocks_scripted_death() {
    with_actor(|host| {
        ok_line(host, "tgm", "God mode enabled.");
        ok_empty(host, "player.kill");
        ok_line(host, "player.getdead", "GetDead = 0");
        ok_line(host, "tgm", "God mode disabled.");
        ok_empty(host, "player.kill");
        ok_line(host, "player.getdead", "GetDead = 1");
    });
}
