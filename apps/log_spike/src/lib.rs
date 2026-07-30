#![no_std]
#[macro_use]
extern crate hito_core;

hito_main!(run);
pub fn run() {

    ok!("this is an ok message - we can use this to log things that are working as expected");

    // `error!`        : something failed
    error!("this is an error message - we can use this to log errors that occur in our code");

    // `warn!`         : something unexpected happened, but it's not a problem
    warn!("this is a warning message - we can use this to log things \
           that are unexpected but not necessarily errors");
    
    // `info!`         : something interesting happened
    info!("expected high-level lifecycle events");

    // `debug!`        : something happened that might be useful for debugging
    debug!("detailed information for debugging purposes - prints file and \
            line number of the log statement, which can be helpful for debugging");

    // `trace!`        : very noisy, step-by-step flow for tracing
    trace!("very detailed information for tracing the execution of the program - \
             prints file and line number of the log statement, which \
             can be helpful for tracing the execution of the program");

    // `backtrace!`     : log a stack trace
    backtrace!("this is a backtrace message - we can use this to \
                log a stack trace, which can be helpful for debugging \
                full stack trace works only in simulator atm");


    // Shorteners
    t!("same as trace! - short for `trace!`");
    d!("same as debug! - short for `debug!`");
    bt!("same as backtrace! - short for `backtrace!`");

}
