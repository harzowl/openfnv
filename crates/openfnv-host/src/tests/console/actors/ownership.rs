//! Console reference and cell ownership handler tests.

use super::*;

#[test]
fn console_ownership_commands_update_reference_and_cell_owner() {
    with_actor(|host| {
        select_actor(host);
        ok_line(host, "isowner", "IsOwner = 0");
        ok_empty(host, "setownership TestActor");
        ok_line(host, "isowner TestActor", "IsOwner = 1");
        ok_line(host, "isowner", "IsOwner = 0");
        ok_line(host, "isowner player", "IsOwner = 0");
        ok_empty(host, "setownership");
        ok_line(host, "isowner", "IsOwner = 1");
        ok_line(host, "isowner player", "IsOwner = 1");
        ok_empty(host, "clearownership");
        ok_line(host, "isowner", "IsOwner = 0");

        ok_empty(host, "setcellownership HostTest TestFaction");
        ok_line(host, "iscellowner HostTest TestFaction", "IsCellOwner = 1");
        ok_line(host, "iscellowner 00000abc TestFaction", "IsCellOwner = 1");
        ok_line(host, "iscellowner 00000abc", "IsCellOwner = 0");
        ok_empty(host, "setcellownership 00000abc");
        ok_line(host, "iscellowner 00000abc", "IsCellOwner = 1");

        ok_line(host, "isinmyownedcell", "IsInMyOwnedCell = 0");
        ok_empty(host, "setcellownership 00000abc TestFaction");
        ok_line(host, "isinmyownedcell", "IsInMyOwnedCell = 1");
        ok_line(host, "player.isinmyownedcell", "IsInMyOwnedCell = 0");
        ok_empty(host, "setcellownership 00000abc TestActor");
        ok_line(host, "isinmyownedcell", "IsInMyOwnedCell = 1");
        ok_empty(host, "setcellownership 00000abc");
        ok_line(host, "player.isinmyownedcell", "IsInMyOwnedCell = 1");

        ok_empty(host, "lock 50");
        ok_empty(host, "unlock 1");
    });
}
