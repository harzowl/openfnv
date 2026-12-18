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
fn console_reference_level_commands() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "getlevel", "level = 5");
        ok_empty(host, "setlevel 7");
        ok_line(host, "getlevel", "level = 7");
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
