//! Input method mode: create the `IMKServer` and run the application loop.

use objc2::rc::{Retained, autoreleasepool};
use objc2::{AnyThread, ClassType, MainThreadMarker};
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSBundle, NSString, ns_string};
use objc2_input_method_kit::IMKServer;

use avro_shared::{APP_NAME, VERSION};

use super::controller::Controller;
use super::state::with_state;
use crate::text::{CONTROLLER_CLASS, IM_BUNDLE_ID, IM_CONNECTION_NAME};

fn info_string(bundle: &NSBundle, key: &NSString) -> Option<Retained<NSString>> {
    bundle
        .objectForInfoDictionaryKey(key)?
        .downcast::<NSString>()
        .ok()
}

pub fn run() {
    let Some(mtm) = MainThreadMarker::new() else {
        log::error!("the input method must run on the main thread");
        std::process::exit(1);
    };
    log::info!("starting {APP_NAME} input method {VERSION}");

    // InputMethodKit looks the controller class up by the name in
    // Info.plist, so it must be registered with the runtime first.
    let cls = Controller::class();
    if cls.name().to_str() != Ok(CONTROLLER_CLASS) {
        log::error!(
            "controller class registered as {:?}, expected {CONTROLLER_CLASS}",
            cls.name()
        );
    }

    let app = NSApplication::sharedApplication(mtm);

    // The application loop has its own autorelease pools; this one covers
    // the setup before it starts.
    let server = autoreleasepool(|_| {
        let bundle = NSBundle::mainBundle();
        let connection = info_string(&bundle, ns_string!("InputMethodConnectionName"))
            .unwrap_or_else(|| NSString::from_str(IM_CONNECTION_NAME));
        let bundle_id = bundle
            .bundleIdentifier()
            .unwrap_or_else(|| NSString::from_str(IM_BUNDLE_ID));
        log::info!("IMKServer connection {connection}, bundle {bundle_id}");

        // SAFETY: designated initializer with valid strings.
        let server = unsafe {
            IMKServer::initWithName_bundleIdentifier(
                IMKServer::alloc(),
                Some(&connection),
                Some(&bundle_id),
            )
        };

        // Load the dictionary and settings now, so the first key press is fast.
        super::guard("startup", (), || {
            with_state(|_| ());
        });
        server
    });
    let Some(server) = server else {
        log::error!("could not create the IMKServer (is the bundle in ~/Library/Input Methods?)");
        std::process::exit(1);
    };

    app.run();
    // The server must live as long as the process (`run` never returns).
    drop(server);
}
