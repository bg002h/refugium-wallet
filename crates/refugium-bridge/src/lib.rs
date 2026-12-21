//! `refugium-bridge`: the route table moved out of `refugium-view` (Studio P0, SP-2.3).
//! `refugium-view` re-exports it as `route`, so `crate::route::Route` keeps working.

pub mod route;
