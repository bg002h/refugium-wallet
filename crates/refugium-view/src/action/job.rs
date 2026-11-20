//! Continue's Build job of Refresh the wait and Move forward (SP-11). RED skeleton.

use refugium_node::core::Core;
use refugium_node::node::Clock;

use crate::balance::AddressApi;

/// A Continue, started.
#[derive(Debug)]
pub struct ActionCall;

/// A Continue, ended.
#[derive(Debug)]
pub struct ActionDone;

/// Run a Continue (on a `STACK_BYTES` thread).
pub fn run_continue(
    call: ActionCall,
    core: &mut dyn Core,
    clock: &dyn Clock,
    api: &dyn AddressApi,
) -> ActionDone {
    let _ = (call, core, clock, api);
    ActionDone
}
