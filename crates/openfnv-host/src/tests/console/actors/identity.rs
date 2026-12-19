//! Console actor identity, alignment and race handlers.

use super::*;

#[test]
fn console_actor_identity_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "isactor", "IsActor = 1");
        ok_line(host, "getiscreature", "GetIsCreature = 0");
        ok_line(host, "getiscreaturetype 0", "GetIsCreatureType = 0");
        ok_line(host, "ischild", "IsChild = 0");
        ok_line(host, "getisplayablerace", "GetIsPlayableRace = 1");
        ok_line(host, "getisrace TestRace", "GetIsRace = 1");
        ok_line(host, "getisrace TestFaction", "GetIsRace = 0");
        ok_line(host, "getisclass TestRace", "GetIsClass = 0");
        ok_line(host, "getissex 0", "GetIsSex = 1");
        ok_line(host, "getissex 1", "GetIsSex = 0");
        ok_line(host, "getisvoicetype TestVoice", "GetIsVoiceType = 1");
        ok_line(host, "getisalignment 1", "GetIsAlignment = 1");
        ok_line(host, "getisalignment 3", "GetIsAlignment = 0");
        ok_line(host, "issneaking", "IsSneaking = 0");
        ok_line(host, "isactorevil", "IsActorEvil = 1");
    });
}

#[test]
fn console_actor_comparison_and_player_identity_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "samerace 01000904", "SameRace = 1");
        ok_line(host, "samesex 01000904", "SameSex = 1");
        ok_line(host, "sameraceaspc", "SameRaceAsPC = 0");
        ok_line(host, "samesexaspc", "SameSexAsPC = 1");
        ok_line(host, "getpcisrace TestRace", "GetPCIsRace = 0");
        ok_line(host, "getpcisclass TestRace", "GetPCIsClass = 0");
        ok_line(host, "getpcissex 0", "GetPCIsSex = 1");
    });
}
