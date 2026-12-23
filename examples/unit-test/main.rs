/*!

Run unit tests on all available credential store modules.

These tests make sure that the credential store meets the API contract
expected by `keyring-core`.

*/

use keyring::{KNOWN_STORES, use_known_store_as_default};
use keyring_core::{Error, unset_default_store};

pub mod runner;

fn main() {
    println!("Running tests on {} stores...", KNOWN_STORES.len());
    for store in KNOWN_STORES {
        match use_known_store_as_default(store) {
            Ok(_) => run_tests(store),
            Err(Error::NotSupportedByStore(s)) => println!("\nSkipping store '{store}': {s}"),
            Err(err) => println!("\nCouldn't instantiate store '{store}': {err:?}"),
        }
    }
    println!("\nFinished running tests.");
}

fn run_tests(store: &str) {
    println!("\nRunning tests on store: {store}...");
    let (succeeded, failed) = runner::run_tests();
    if failed == 0 {
        println!("Summary for {store}: all {succeeded} tests succeeded.");
    } else if failed == 1 {
        println!("Summary for {store}: {succeeded} tests succeeded; 1 test failed.");
    } else if succeeded == 1 {
        println!("Summary for {store}: 1 test succeeded; {failed} tests failed.");
    } else {
        println!("Summary for {store}: {succeeded} tests succeeded; {failed} tests failed.");
    }
    unset_default_store();
}
