// Opaque iframes cannot change history to the simulated store's URL.
// Keep an independent location and preserve the browser's event semantics.
const location = new URL("https://appstore.test.invalid/");
const history = {
    length: 1,
    replaceState(_s: unknown, _name: string, path: string) {
        location.href = new URL(path, location).href;
    },
    pushState(s: unknown, name: string, path: string) {
        this.replaceState(s, name, path);
        this.length++;
    },
};
export const window = Object.assign(new EventTarget(), {
    history, location, scrollTo: () => undefined,
});
