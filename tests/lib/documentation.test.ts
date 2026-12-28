import { suite } from "../spec";
import { pairDocumentation } from "../../ui/reader/developer.mjs";

const { it, expect } = suite("release documentation");
it("pairs a named server schema with its own annotations only while the exact bytes match", async () => {
    const encode = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
    const path = "server/demo-query.schema.json";
    const schema = encode({ service: "demo+1", types: {}, actions: {} });
    const sha256 = "87419dc13f3f22a1d670d4be7a711625d0bb7ebdea28d843e9958dc2958676d8";
    const annotations = { format: "psibase.api-docs", version: 1, service: "demo+1", schemaSha256: sha256 };
    const entries = { "Actions/demo+1/read": { description: "Read a record." } };
    const notes = { format: "psibase.explorer", version: 1, schemas: { [path]: { sha256, entries } } };
    const files = new Map([[path, schema], ["schema/demo-rpc.docs.json", encode(annotations)]]);
    const source = new Map([["docs/api-reference.json", encode(notes)]]);
    const read = async () => (await pairDocumentation({ files, source, schemas: [path] })).documentation;
    expect((await read()).get(path)).toEqual({ native: annotations, entries });
    files.set("schema/demo-rpc.docs.json", encode({ ...annotations, service: "foreign" }));
    expect((await read()).get(path)).toEqual({ native: null, entries });
    files.set(path, new Uint8Array([...schema, 32]));
    expect((await read()).size).toBe(0);
});
