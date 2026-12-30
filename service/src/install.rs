//! The owner signs every action. App Store has no runAs grant, no mutable
//! installation authority, and never calls an app it is about to install.
use psibase::{
    files_format::{sha256, Cid},
    services::{accounts, auth_delegate, http_server, ipfs, packages, setcode},
    AccountNumber, Action, Checksum256, ServiceSchema, ServiceWrapper,
};

pub const MAX_SCHEMAS: usize = 256 * 1024;

pub fn schemas_for(
    owner: AccountNumber,
    texts: &[String],
) -> Result<Vec<ServiceSchema>, &'static str> {
    if owner.value == 0 || owner.is_subaccount() || !(1..=256).contains(&texts.len())
        || texts.iter().map(String::len).sum::<usize>() > MAX_SCHEMAS
    {
        return Err("Expected app schemas in subaccount order, up to 256 KiB in total.");
    }
    let mut previous = None;
    texts.iter().map(|text| {
        let schema: ServiceSchema = psio::from_ijson(text).map_err(|_| "Invalid service schema.")?;
        let (base, sub) = schema.service.split();
        if base != owner || previous.map_or(sub.0 != 0, |last| sub.0 <= last) {
            return Err("Name the primary service first and each owned subaccount once, in order.");
        }
        let method = match sub.0 {
            0 => None,
            1 => Some("serveSys"),
            255 => Some("verifySys"),
            _ => Some("index"),
        };
        if let Some(name) = method {
            if !schema.actions.contains_key(name) {
                return Err("Missing query, index or validation entry point.");
            }
        }
        previous = Some(sub.0);
        Ok(schema)
    }).collect()
}

/// The canonical output of the SDK. Check the same paths in the signed
/// deploy action and in the exact folder whose CID the owner approved.
fn stem(owner: AccountNumber, sub: u8) -> String {
    match sub {
        0 => format!("server/{owner}"),
        1 => format!("server/{owner}-query"),
        255 => format!("server/{owner}-validate"),
        n => format!("server/{owner}-index{}", n - 1),
    }
}

/// Shared by the approval plugin and the on-chain check. The CLI may sign
/// the query schema as +1 directly. The single-sender browser uses actAs,
/// which independently checks the owner, its signature and the delegation.
pub fn actions(
    owner: AccountNumber, folder: &str, expected: &str,
    hashes: &[Checksum256], texts: &[String], delegated: bool,
) -> Result<Vec<Action>, &'static str> {
    let schemas = schemas_for(owner, texts)?;
    if hashes.len() != schemas.len() || hashes.contains(&[0; 32]) {
        return Err("Expected one nonzero digest per module.");
    }
    let mut result = Vec::new();
    for target in schemas.iter().skip(1).map(|schema| schema.service) {
        result.push(accounts::Wrapper::pack_from(owner).preapproveAcc(target));
        result.push(auth_delegate::Wrapper::pack_from(owner).newAccount(
            target, owner, accounts::NewAccountMode::MatchExisting,
        ));
        if target.subaccount().0 == 1 {
            result.push(http_server::Wrapper::pack_from(owner).registerServer(target));
        }
    }
    for (schema, digest) in schemas.iter().zip(hashes) {
        result.push(setcode::Wrapper::pack_from(owner).authCode(schema.service, *digest, 0, 0));
    }
    let files = schemas.iter().map(|schema| {
        let sub = schema.service.subaccount().0;
        ipfs::CodeFile { sub, name: format!("{}.wasm", stem(owner, sub)) }
    }).collect();
    result.push(ipfs::Wrapper::pack_from(owner).deploy(folder.to_owned(), files, false));
    for schema in schemas {
        let target = schema.service;
        let act = packages::Wrapper::pack_from(target).setSchema(schema);
        if delegated && target != owner {
            result.push(auth_delegate::Wrapper::pack_from(owner).actAs(target, vec![act]));
        } else {
            result.push(act);
        }
    }
    result.push(crate::Wrapper::pack_from(owner).install(folder.to_owned(), expected.to_owned(), texts.to_vec()));
    result.push(crate::Wrapper::pack_from(owner).release(folder.to_owned(), expected.to_owned()));
    Ok(result)
}

// getTransaction returns the pinned network transaction. Its claims name
// full verifier hashes. Never unpack the unrelated claims or action payloads.
mod authorized {
    use psibase::{
        call_or_abort, get_service, services::transact, Action, ActionPsszAccessors, Checksum256,
        ServiceWrapper, Tapos,
    };

    #[derive(psio::PsszPack)]
    struct Claim {
        verifier: Checksum256,
        raw_data: Vec<u8>,
    }

    #[derive(psio::PsszPack, psio::PsszView)]
    struct Transaction {
        tapos: Tapos,
        actions: Vec<Action>,
        claims: Vec<Claim>,
    }

    pub fn transaction() -> Vec<u8> {
        let action = transact::Wrapper::pack_from(get_service()).getTransaction();
        call_or_abort(action.sender, action.service, action.method, &action.rawData, 0)
    }

    pub fn contains(transaction: &[u8], required: &[Action]) -> bool {
        let actions = psio::PsszView::<Transaction>::trusted(transaction).actions();
        if required.is_empty() || required.len() > actions.len() {
            return false;
        }
        (0..=actions.len() - required.len()).any(|start| {
            required.iter().enumerate().all(|(offset, expected)| {
                let action = actions.get(start + offset);
                action.sender().bytes() == expected.sender.value.to_le_bytes()
                    && action.service().bytes() == expected.service.value.to_le_bytes()
                    && action.method().bytes() == expected.method.value.to_le_bytes()
                    && action.rawData().bytes() == expected.rawData.as_slice()
            })
        })
    }
}

pub fn check_install(owner: AccountNumber, folder: &str, expected: &str, texts: &[String]) -> Result<(), &'static str> {
    use psibase::{DbId, KvHandle, KvMode};
    if crate::atomic_release::release_path(folder).is_none() || expected.len() != 59 {
        return Err("Invalid staged installation.");
    }
    let schemas = schemas_for(owner, texts)?;
    let native = KvHandle::new(DbId::Native, &[], KvMode::Read);
    let mut hashes = Vec::new();
    for (index, schema) in schemas.iter().enumerate() {
        let account = schema.service;
        let sub = account.subaccount().0;
        if sub != 0 && (
            accounts::Wrapper::call().getAuthOf(account) != auth_delegate::Wrapper::SERVICE
            || auth_delegate::Wrapper::call().getOwner(account) != Some(owner)
            || (sub == 1 && http_server::Wrapper::call().getServer(owner) != Some(account))
        ) {
            return Err("Each subaccount must belong to the app and its +1 query must serve the site.");
        }
        let resolve = |suffix: &str| {
            let path = format!("{}.{suffix}", stem(owner, sub));
            r_ipfs::Wrapper::call().resolve(owner, folder.into(), path)
                .filter(|entry| entry.version == expected && entry.kind == "file" && entry.encoding.is_empty())
                .ok_or("Missing file or changed installation folder.")
        };
        let row = psibase::kv_get::<psibase::CodeRow, _>(&native, &psibase::code_key(account))
            .ok().flatten().ok_or("Service installation failed.")?;
        let wasm = resolve("wasm")?;
        // For larger files the exact ipfs.deploy below reads all chunks,
        // checks the hash itself and consumes the matching authCode.
        if wasm.single_chunk {
            // Files names raw bytes. SetCode names the stored Brotli stream.
            let cid = Cid::parse(&wasm.handle).filter(Cid::is_raw)
                .ok_or("Expected a raw module chunk.")?;
            let module = r_ipfs::read::chunk_bytes(&cid.digest)
                .ok_or("Missing module bytes.")?;
            if psibase::app_deploy::deployed_code_hash(&module) != row.codeHash {
                return Err("Installed code differs from the approved module.");
            }
        }
        let published = resolve("schema.json")?;
        if published.handle != Cid::raw(sha256(texts[index].as_bytes())).to_string()
            || packages::Wrapper::call().getSchema(account).as_ref() != Some(schema)
        {
            return Err("Installed schema differs from the approved file.");
        }
        hashes.push(row.codeHash);
    }
    let tx = authorized::transaction();
    for delegated in [true, false] {
        let required = actions(owner, folder, expected, &hashes, texts, delegated)?;
        if authorized::contains(&tx, &required) {
            return Ok(());
        }
    }
    Err("The owner must approve the exact service installation and release together.")
}
