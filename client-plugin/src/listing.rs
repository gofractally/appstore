use crate::{
    api::{Listing, ListingReview},
    Service,
};
use psibase::{files_format::Cid, ServiceWrapper};
use psibase_client_plugin::{self as pcp, envelope, host, kind, table, Error, Result, Table};
use psio::{JsonText, PsszPack, PsszUnpack, ToPsszSchema};

const STORE: &str = "appstore";
const LIFETIME_MS: u64 = 5 * 60 * 1000;

#[derive(Debug, Clone, Default, PartialEq, Eq, PsszPack, PsszUnpack, ToPsszSchema, JsonText)]
pub struct Approval {
    pub review: ListingReview,
    chain: String,
    created: u64,
    choice: Option<bool>,
}
table!(Approval as "SingleListingApproval", persistent, String, |row| row.review.account.clone());

impl Approval {
    fn current(&self) -> bool {
        let now = pcp::now_ms();
        self.chain == pcp::rt::chain()
            && self.review.account == host::user()
            && self.created <= now
            && now - self.created < LIFETIME_MS
    }
}

fn unavailable() -> Error {
    Error::of(
        kind::REFUSED,
        "This listing request is unavailable or has expired.",
    )
}

pub async fn pending(id: &str) -> Result<Approval> {
    if host::service() != STORE || host::sender() != "appstore/view" || host::origin() != STORE {
        return Err(unavailable());
    }
    Table::<Approval>::new()
        .get(&host::user())
        .await?
        .filter(|row| row.current() && row.choice.is_none() && row.review.id == id)
        .ok_or_else(unavailable)
}

pub async fn answer(id: String, allow: bool) -> Result<()> {
    let old = pending(&id).await?;
    let next = Approval {
        choice: Some(allow),
        ..old.clone()
    };
    if !Table::<Approval>::new().put_if(&next, Some(&old)).await? || !next.current() {
        return Err(unavailable());
    }
    let _ = host::dismiss(id.clone()).await;
    let _ = host::dismiss_to(id, old.review.app, "/").await;
    Ok(())
}

async fn present(id: &str) -> Result<()> {
    let _ = host::present("request", id.to_owned()).await;
    Err(Error::needs_user(
        STORE,
        id,
        "Review the public card in App Store.",
    ))
}

pub async fn list_into(
    tx: Option<u64>,
    account: String,
    folder_id: [u8; 36],
    listing: Listing,
) -> Result<()> {
    let app = host::sender();
    if host::service() != STORE
        || !envelope::valid_app(&app)
        || app == STORE
        || app == envelope::HOST
        || app != host::origin()
        || account.is_empty()
        || account != host::user()
        || pcp::rt::chain().is_empty()
    {
        return Err(unavailable());
    }
    let cid = Cid::from_bytes(&folder_id)
        .filter(|id| !id.is_raw() && id.digest != [0; 32])
        .ok_or_else(unavailable)?;
    if !appstore::text_ok(&listing.title, appstore::MAX_NAME)
        || !(listing.summary.is_empty() || appstore::text_ok(&listing.summary, appstore::MAX_LINE))
        || appstore::category_of(&listing.category).is_none()
    {
        return Err(Error::new("Check the listing title, summary and category."));
    }
    let table = Table::<Approval>::new();
    let previous = table.get(&account).await?;
    let mut review = ListingReview {
        id: String::new(),
        app,
        account,
        cid: cid.to_string(),
        listing,
    };
    if let Some(row) = previous.as_ref() {
        review.id.clone_from(&row.review.id);
        if row.current() && row.review == review {
            match (tx, row.choice) {
                (None, None) => return present(&review.id).await,
                (None, Some(true)) => return Ok(()),
                (_, Some(false)) => {
                    if !table.erase_if(&review.account, row).await? {
                        return Err(unavailable());
                    }
                    return Err(Error::of(kind::DECLINED, "You declined this listing."));
                }
                (Some(handle), Some(true)) => {
                    // Erase before adding. A competing tab or failed add cannot reuse consent.
                    if !table.erase_if(&review.account, row).await? || !row.current() {
                        return Err(unavailable());
                    }
                    let card = review.listing;
                    let action = Service::pack().list(
                        "/site".into(),
                        card.title,
                        card.summary,
                        card.category,
                    );
                    return host::join_transaction(handle)
                        .add_allowed(
                            action.method.to_string(),
                            action.rawData,
                            host::Allowed::Once,
                        )
                        .await;
                }
                (Some(_), None) => return Err(unavailable()),
            }
        }
    }
    if tx.is_some() {
        return Err(unavailable());
    }
    review.id = request_id()?;
    let next = Approval {
        review,
        chain: pcp::rt::chain(),
        created: pcp::now_ms(),
        choice: None,
    };
    if !table.put_if(&next, previous.as_ref()).await? || !next.current() {
        return Err(unavailable());
    }
    present(&next.review.id).await
}

fn request_id() -> Result<String> {
    let mut bytes = [0u8; 16];
    #[cfg(target_arch = "wasm32")]
    {
        #[link(wasm_import_module = "wasi_snapshot_preview1")]
        extern "C" {
            fn random_get(buffer: *mut u8, length: usize) -> i32;
        }
        if unsafe { random_get(bytes.as_mut_ptr(), bytes.len()) } != 0 {
            return Err(Error::new("The host could not create a request ID."));
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::io::Read;
        std::fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut bytes))
            .map_err(|_| Error::new("The host could not create a request ID."))?;
    }
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
