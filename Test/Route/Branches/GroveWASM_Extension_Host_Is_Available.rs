//! # LibraryMountain::Test::Route::Branches::GroveWASM_Extension_Host_Is_Available: GroveWASM extension host is now available

#[test]
fn Fn() {

    let Grove = Lookup::Preset::Fn("Grove").expect("grove preset");

    assert_eq!(Grove.ExtensionHost, ExtensionHost::Enum::DimensionExtensionHost::GroveWASM);

    assert!(    Route::Branch::Predicate::Extension_Host_Available::Fn(&Grove),    "GroveWASM now has a runnable Grove host launch path via ExtensionHostGrove feature"
    );

    let GroveWeb = Lookup::Preset::Fn("GroveWeb").expect("grove web preset");

    assert_eq!(GroveWeb.ExtensionHost, ExtensionHost::Enum::DimensionExtensionHost::GroveWASM);

    assert!(        Route::Branch::Predicate::Extension_Host_Available::Fn(&GroveWeb),        "GroveWeb selects the same available GroveWASM host"
    );

    for Name in ["Sidecar", "Bundled", "Embedded", "IPC", "Sky"] {        let Route = Lookup::Preset::Fn(Name).expect("cocoon preset");

        assert!(            Route::Branch::Predicate::Extension_Host_Available::Fn(&Route),            "{Name}: Cocoon extension host keeps its launch path"        );    }

    for Name in ["Worker", "WorkerBrowser"] {        let Route = Lookup::Preset::Fn(Name).expect("worker preset");

        assert!(            Route::Branch::Predicate::Extension_Host_Available::Fn(&Route),            "{Name}: WebWorker extension host keeps its in-workbench launch path"        );    }

    for Name in ["Minimal", "Static", "Server"] {        let Route = Lookup::Preset::Fn(Name).expect("preset");

        assert!(            Route::Branch::Predicate::Extension_Host_Available::Fn(&Route),            "{Name}: routes without GroveWASM are not marked unavailable"        );    }
}

use LibraryMountain::Route::{
    self,
    Dimension::ExtensionHost,
    Lookup::{self, Preset},
};
