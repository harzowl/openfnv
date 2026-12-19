//! Console actor-value and health handler tests.

use super::*;

#[test]
fn console_player_actor_values_modify_and_force() {
    with_actor(|host| {
        ok_line(host, "player.getav health", "health = 100.00");
        ok_empty(host, "player.setav luck 9");
        ok_line(host, "player.getbaseav luck", "luck = 9.00");
        ok_empty(host, "player.modav luck 2");
        ok_line(host, "player.getpermav luck", "luck = 11.00");
        ok_empty(host, "player.forceav luck 4");
        ok_line(host, "player.getav luck", "luck = 4.00");
    });
}

#[test]
fn console_reference_health_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "getav health", "health = 200.00");
        ok_empty(host, "damageav health 50");
        ok_line(host, "gethealthpercentage", "HealthPercentage = 75.00");
        ok_empty(host, "restoreav health 50");
        ok_empty(host, "resethealth");
        ok_line(host, "gethealthpercentage", "HealthPercentage = 100.00");
    });
}

#[test]
fn console_spawn_commands_place_references_and_apply_health() {
    with_actor(|host| {
        ok_line(
            host,
            "player.placeatmehealthpercent TestActor 50",
            "Reference = FF000800",
        );
        ok_empty(host, "prid FF000800");
        ok_line(host, "gethealthpercentage", "HealthPercentage = 50.00");
        ok_line(host, "player.placeatme TestActor", "Reference = FF000801");
    });
}

#[test]
fn console_reference_level_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "getlevel", "level = 5");
        ok_empty(host, "setlevel 7");
        ok_line(host, "getlevel", "level = 7");
    });
}

#[test]
fn console_player_skill_and_attribute_commands() {
    with_actor(|host| {
        ok_empty(host, "modpcskill guns 10");
        ok_line(host, "player.getav guns", "guns = 10.00");
        ok_empty(host, "modpcattribute luck 2");
        ok_line(host, "player.getav luck", "luck = 7.00");
        ok_empty(host, "advancepcskill science 5");
        ok_line(host, "player.getav science", "science = 5.00");
    });
}

#[test]
fn console_actor_value_info_reports_layers() {
    with_actor(|host| {
        select_actor(host);

        let lines = crate::console::commands::execute_line("getactorvalueinfo luck", host, None);

        assert!(lines[0].contains("luck"), "{lines:?}");
        assert!(lines.iter().any(|line| line == "Current Value: 7.00"));
    });
}
