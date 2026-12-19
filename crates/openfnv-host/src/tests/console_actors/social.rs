//! Console faction, perk and disposition handler tests.

use super::*;

#[test]
fn console_faction_membership_and_rank_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "getinfaction TestFaction", "GetInFaction = 1");
        ok_line(host, "getfactionrank TestFaction", "GetFactionRank = 1");
        ok_empty(host, "modfactionrank TestFaction 2");
        ok_line(host, "getfactionrank TestFaction", "GetFactionRank = 3");
        ok_empty(host, "removefromallfactions");
        ok_line(host, "getinfaction TestFaction", "GetInFaction = 0");
    });
}

#[test]
fn console_perk_and_disposition_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "addperk TestPerk", "AddPerk = 1");
        ok_line(host, "hasperk TestPerk", "HasPerk = 1");
        ok_empty(host, "removeperk TestPerk");
        ok_line(host, "hasperk TestPerk", "HasPerk = 0");
        ok_line(host, "getdisposition player", "GetDisposition = 10");
        ok_line(host, "setdisposition player 60", "SetDisposition = 60");
        ok_line(host, "hasfrienddisposition", "HasFriendDisposition = 1");
    });
}

#[test]
fn console_actor_flag_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_empty(host, "setplayerteammate 1");
        ok_line(host, "getplayerteammate", "GetPlayerTeammate = 1");
        ok_empty(host, "\"01000904\".setunconscious 1");
        ok_line(host, "getunconscious", "GetUnconscious = 1");
        ok_line(host, "player.getunconscious", "GetUnconscious = 0");
        ok_empty(host, "setunconscious 0");
        ok_line(host, "getunconscious", "GetUnconscious = 0");
        ok_empty(host, "setunconscious 1");
        ok_line(host, "getunconscious", "GetUnconscious = 1");
        ok_line(host, "player.getunconscious", "GetUnconscious = 0");
    });
}
