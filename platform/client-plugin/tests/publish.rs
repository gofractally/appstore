use appstore_client_plugin::{
    __dispatcher as plugin,
    api::{
        api::args::{answer_listing, list_into, listing_request},
        Listing, ListingReview,
    },
};
use psibase::{files_format::Cid, ServiceWrapper};
use psibase_client_plugin::envelope::{Envelope, ERROR, HOST, OK};
use psibase_client_plugin::host::{api::args, Action, Allowed};
use psibase_client_plugin::rt::{self, testing as broker};
use psibase_client_plugin::store::Store;
use psio::{from_pssz, to_pssz};

const VIEW: &str = "appstore/view";
const CALLER: &str = "pside";
type Reply = Result<Vec<u8>, String>;

fn card() -> Listing {
    Listing {
        title: "A to-do list".into(),
        summary: "Plan the day".into(),
        category: "tools".into(),
    }
}

fn request(tx: Option<u64>) -> list_into {
    list_into {
        tx,
        account: "alice".into(),
        folder_id: Cid::node([7; 32]).to_bytes(),
        listing: card(),
    }
}

#[derive(Default)]
struct Host {
    rows: Store,
    prompted: String,
    calls: u64,
    added: Vec<args::tx_add_allowed>,
    conflict: bool,
    reject: bool,
}

impl Host {
    fn new() -> Self {
        broker::reset();
        broker::login(plugin, "alice", "appstore", "local");
        broker::sent();
        Self::default()
    }

    fn call(&mut self, sender: &str, origin: &str, method: &str, body: Vec<u8>) -> Reply {
        self.calls += 1;
        rt::deliver(
            Envelope {
                instance: rt::instance(),
                request: self.calls,
                from: sender.into(),
                origin: Some(origin.into()),
                method: method.into(),
                body,
                ..Default::default()
            },
            plugin,
        );
        for _ in 0..18 {
            for e in broker::sent() {
                if e.in_reply_to == Some(self.calls) {
                    return if e.method == OK {
                        Ok(e.body)
                    } else {
                        Err(from_pssz(&e.body).unwrap())
                    };
                }
                assert_eq!(e.to, HOST);
                let mut status = OK;
                let data = match e.method.as_str() {
                    "card_changed" if e.request == 0 => continue,
                    "subscribe" => continue,
                    "table_get" => {
                        let args::table_get { table, key } = from_pssz(&e.body).unwrap();
                        to_pssz(&self.rows.get(&table, &key))
                    }
                    "table_apply" => {
                        let input: args::table_apply = from_pssz(&e.body).unwrap();
                        assert!(input.writes.iter().all(|change| change.check));
                        to_pssz(&(!self.conflict && self.rows.apply(&input.writes)))
                    }
                    "present" => {
                        let present: args::present = from_pssz(&e.body).unwrap();
                        self.prompted = present.request;
                        vec![]
                    }
                    "dismiss" | "dismiss_to" => vec![],
                    "tx_add_allowed" => {
                        self.added.push(from_pssz(&e.body).unwrap());
                        if self.reject {
                            status = ERROR;
                            to_pssz(&"transaction refused".to_string())
                        } else {
                            vec![]
                        }
                    }
                    other => panic!("unexpected host call {other}"),
                };
                broker::reply(plugin, e.request, status, data);
            }
        }
        panic!("no answer to {method}")
    }

    fn list(&mut self, request: list_into) -> Reply {
        self.call(CALLER, CALLER, "list_into", to_pssz(&request))
    }

    fn ask(&mut self) -> String {
        assert!(self.list(request(None)).unwrap_err().contains("needs-user"));
        assert_eq!(self.prompted.len(), 32);
        self.prompted.clone()
    }

    fn answer(&mut self, id: &str, allow: bool) -> Reply {
        self.call(
            VIEW,
            "appstore",
            "answer_listing",
            to_pssz(&answer_listing {
                id: id.into(),
                allow,
            }),
        )
    }

    fn approve(&mut self) {
        let id = self.ask();
        self.answer(&id, true).unwrap();
    }
}

#[test]
fn the_view_sees_the_exact_request_and_only_one_append_consumes_its_decision() {
    let mut host = Host::new();
    assert!(host.list(request(Some(44))).is_err());
    let id = host.ask();
    assert_eq!(host.ask(), id);
    let read = to_pssz(&listing_request { id: id.clone() });
    assert!(host
        .call(CALLER, CALLER, "listing_request", read.clone())
        .is_err());
    let shown: ListingReview = from_pssz(
        &host
            .call(VIEW, "appstore", "listing_request", read.clone())
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        shown,
        ListingReview {
            id: id.clone(),
            app: CALLER.into(),
            account: "alice".into(),
            cid: Cid::node([7; 32]).to_string(),
            listing: card()
        }
    );
    assert!(host
        .call(
            CALLER,
            CALLER,
            "answer_listing",
            to_pssz(&answer_listing {
                id: id.clone(),
                allow: true
            })
        )
        .is_err());
    assert!(host.list(request(Some(44))).is_err());
    host.answer(&id, true).unwrap();
    assert!(host.answer(&id, true).is_err());
    assert!(host
        .call(VIEW, "appstore", "listing_request", read)
        .is_err());
    host.list(request(None)).unwrap();
    host.list(request(None)).unwrap();
    assert!(host.added.is_empty());
    host.list(request(Some(44))).unwrap();
    assert!(host.list(request(Some(45))).is_err());
    assert_eq!(host.added.len(), 1);
    let added = &host.added[0];
    assert_eq!(added.handle, 44);
    assert_eq!(added.how, Allowed::Once as u8);
    let expected = appstore::Wrapper::pack().list(
        "/site".into(),
        card().title,
        card().summary,
        card().category,
    );
    assert_eq!(
        added.actions,
        vec![Action {
            method: "list".into(),
            data: expected.rawData
        }]
    );
}

#[test]
fn another_caller_origin_account_chain_card_or_folder_cannot_use_a_decision() {
    let mut host = Host::new();
    host.approve();
    for (sender, origin) in [
        ("other", "other"),
        (CALLER, "other"),
        ("other", CALLER),
        ("pside/view", CALLER),
        ("appstore", "appstore"),
        (HOST, HOST),
    ] {
        assert!(host
            .call(sender, origin, "list_into", to_pssz(&request(Some(44))))
            .is_err());
    }
    for changed in [
        list_into {
            account: "bob".into(),
            ..request(Some(44))
        },
        list_into {
            folder_id: Cid::node([8; 32]).to_bytes(),
            ..request(Some(44))
        },
        list_into {
            listing: Listing {
                title: "New title".into(),
                ..card()
            },
            ..request(Some(44))
        },
        list_into {
            listing: Listing {
                summary: "Changed".into(),
                ..card()
            },
            ..request(Some(44))
        },
        list_into {
            listing: Listing {
                category: "games".into(),
                ..card()
            },
            ..request(Some(44))
        },
    ] {
        assert!(host.list(changed).is_err());
    }
    broker::login(plugin, "alice", "appstore", "remote");
    broker::sent();
    assert!(host.list(request(Some(44))).is_err());
    broker::login(plugin, "bob", "appstore", "local");
    broker::sent();
    assert!(host.list(request(Some(44))).is_err());
    assert!(host.added.is_empty());
}

#[test]
fn stale_replaced_declined_and_consumed_decisions_never_add_an_action() {
    let mut host = Host::new();
    let first = host.ask();
    let changed = list_into {
        folder_id: Cid::node([8; 32]).to_bytes(),
        ..request(None)
    };
    assert!(host.list(changed).unwrap_err().contains("needs-user"));
    assert_ne!(first, host.prompted);
    assert!(host.answer(&first, true).is_err());
    let second = host.ask();
    host.answer(&second, false).unwrap();
    assert!(host.list(request(None)).unwrap_err().contains("declined"));
    assert!(host.list(request(Some(44))).is_err());
    host.approve();
    broker::advance(300_000);
    assert!(host.list(request(Some(44))).is_err());
    host.approve();
    host.conflict = true;
    assert!(host.list(request(Some(44))).is_err());
    assert!(host.added.is_empty());
    host.conflict = false;
    host.reject = true;
    assert!(host
        .list(request(Some(44)))
        .unwrap_err()
        .contains("transaction refused"));
    assert!(host.list(request(Some(45))).is_err());
    assert_eq!(host.added.len(), 1);
}

#[test]
fn bad_folders_and_cards_are_refused_before_showing_a_prompt() {
    let mut host = Host::new();
    for invalid in [
        list_into {
            folder_id: [0; 36],
            ..request(None)
        },
        list_into {
            folder_id: Cid::raw([3; 32]).to_bytes(),
            ..request(None)
        },
        list_into {
            listing: Listing {
                title: " ".into(),
                ..card()
            },
            ..request(None)
        },
        list_into {
            listing: Listing {
                summary: "bad\nline".into(),
                ..card()
            },
            ..request(None)
        },
        list_into {
            listing: Listing {
                category: "unknown-category".into(),
                ..card()
            },
            ..request(None)
        },
    ] {
        assert!(host.list(invalid).is_err());
    }
    assert!(host.prompted.is_empty());
    assert!(host.added.is_empty());
}
