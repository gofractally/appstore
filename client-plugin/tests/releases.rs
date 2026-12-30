//! Exercise the binary plugin interface against a broker with one active
//! transaction. The ID appears only in the plugin-to-host protocol.
use appstore_client_plugin::{
    __dispatcher as plugin,
    api::{Listing, Modules},
};
use psibase::{files_format::Cid, ToServiceSchema};
use psibase_client_plugin::{
    envelope::{Envelope, ERROR, HOST, OK},
    host::{api::args, Allowed},
    rt::testing as broker,
    store::Store,
};
use psio::{from_pssz, to_pssz};

fn login() {
    broker::reset();
    broker::login(plugin, "alice", "appstore", "chain");
    broker::sent(); // Ignore the initial live query.
}

fn next(method: &str) -> Envelope {
    let mut sent = broker::sent();
    sent.retain(|e| !(e.to == HOST && e.method == "card_changed" && e.request == 0));
    assert_eq!(sent.len(), 1, "{sent:?}");
    let e = sent.pop().unwrap();
    assert_eq!(e.method, method, "{e:?}");
    e
}

fn request(method: &str, tx: Option<u64>) {
    let card = Listing {
        title: "Example".into(),
        summary: String::new(),
        category: "tools".into(),
    };
    let name = "release-1".to_string();
    let expected = Cid::node([1; 32]).to_string();
    let body = match method {
        "request_release" => to_pssz(&(name, expected)),
        "request_listing" => to_pssz(&(name, expected, card)),
        "request_install" => {
            let mut schema = psibase::services::common_api::Wrapper::actions_schema();
            schema.service = psibase::AccountNumber::from_exact("alice").unwrap();
            let modules = Modules {
                hashes: vec![[2; 32]],
                schemas: vec![serde_json::to_string(&schema).unwrap()],
            };
            to_pssz(&(name, expected, Some(card), modules))
        }
        _ => unreachable!(),
    };
    broker::request(plugin, "pside", 1, method, body);
    let lookup = next("tx_callers");
    assert_eq!(lookup.to, HOST);
    from_pssz::<args::tx_callers>(&lookup.body).unwrap();
    broker::reply(plugin, lookup.request, OK, to_pssz(&tx));
}

fn read_then_write(store: &mut Store) {
    let read = next("table_get");
    let a: args::table_get = from_pssz(&read.body).unwrap();
    broker::reply(
        plugin,
        read.request,
        OK,
        to_pssz(&store.get(&a.table, &a.key)),
    );
    let write = next("table_apply");
    let a: args::table_apply = from_pssz(&write.body).unwrap();
    assert!(a.writes.iter().all(|row| row.check));
    assert!(store.apply(&a.writes));
    broker::reply(plugin, write.request, OK, to_pssz(&true));
}

#[test]
fn no_open_transaction_means_no_prompt_or_saved_request() {
    login();
    for method in ["request_release", "request_listing", "request_install"] {
        request(method, None);
        let error = next(ERROR);
        assert!(from_pssz::<String>(&error.body)
            .unwrap()
            .contains("Open a transaction"));
    }
}

#[test]
fn the_approved_site_and_listing_are_appended_together_once() {
    login();
    let mut store = Store::default();
    request("request_listing", Some(29));
    read_then_write(&mut store);
    let prompt = next("present");
    let args: args::present = from_pssz(&prompt.body).unwrap();
    broker::reply(plugin, prompt.request, OK, vec![]);
    next(ERROR); // needs-user

    broker::request(
        plugin,
        "appstore/view",
        2,
        "answer_listing",
        to_pssz(&(args.request, true)),
    );
    read_then_write(&mut store);
    for method in ["dismiss", "dismiss_to"] {
        let close = next(method);
        broker::reply(plugin, close.request, OK, vec![]);
    }
    next(OK);

    request("request_listing", Some(29));
    read_then_write(&mut store);
    let add = next("tx_add_allowed");
    let a: args::tx_add_allowed = from_pssz(&add.body).unwrap();
    assert_eq!(a.handle, 29);
    assert_eq!(a.how, Allowed::Once as u8);
    assert_eq!(a.actions.len(), 2);
    assert_eq!(a.actions[0].method, "release");
    assert_eq!(a.actions[1].method, "list");
    broker::reply(plugin, add.request, OK, vec![]);
    next(OK);

    request("request_listing", Some(30));
    read_then_write(&mut store);
    let prompt = next("present");
    broker::reply(plugin, prompt.request, OK, vec![]);
    next(ERROR);
}
