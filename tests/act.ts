// React's production browser build omits its development-only act().
// Flush the render, event and effect updates in each step explicitly.
import { flushSync } from "react-dom";
export async function act(work: () => Promise<unknown>) {
    await flushSync(work);
    flushSync(() => {});
}
