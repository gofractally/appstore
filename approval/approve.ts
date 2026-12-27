import { clientPlugin } from "/common/common-lib.js";

import type { Methods } from "@psibase/appstore";

type Decisions = Pick<Methods, "listing_request" | "answer_listing">;
const plugin = clientPlugin<Decisions>();
function el(id: "allow" | "deny"): HTMLButtonElement;
function el(id: string): HTMLElement;
function el(id: string) {
    const node = document.getElementById(id);
    if (!node) throw new Error("Missing approval element " + id);
    if ((id === "allow" || id === "deny") && !(node instanceof HTMLButtonElement))
        throw new Error("Invalid approval control " + id);
    return node;
}
const params = new URLSearchParams(location.search);
const id = params.get("request");
const user = params.get("user");
let active = true;

function finish(message: string) {
    active = false;
    el("request").hidden = true;
    el("status").textContent = message;
}
function failed(error: unknown) {
    if (active) finish(error instanceof Error && error.message || "Open the listing request again.");
}

async function openRequest() {
    if (!id || !/^[0-9a-f]{32}$/.test(id)) throw new Error("No pending listing request.");
    const row = await plugin.call("listing_request", { id });
    if (!active) return;
    if (row.id !== id || (user && row.account !== user))
        throw new Error("Open this request with the account that started it.");
    el("app").textContent = "@" + row.app;
    el("account").textContent = "@" + row.account;
    el("expected").textContent = row.cid;
    el("card-title").textContent = row.listing.title;
    el("card-summary").textContent = row.listing.summary || "(No summary)";
    el("card-category").textContent = row.listing.category;

    async function decide(allow: boolean) {
        if (!active || el("allow").disabled) return;
        el("allow").disabled = el("deny").disabled = true;
        el("status").textContent = "Saving your decision…";
        await plugin.callAs(row.account, "answer_listing", { id: row.id, allow });
        if (active) finish(allow ? "Approved once. Return to the requesting app to check publication." : "Declined.");
    }
    el("deny").onclick = () => decide(false).catch(failed);
    el("allow").onclick = () => decide(true).catch(failed);
    el("status").textContent = "";
    el("request").hidden = false;
}
plugin.onSession(() => finish("Account changed. Open the listing request again."));
openRequest().catch(failed);
