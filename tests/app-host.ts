// The account and notification components are replaced at the same
// boundaries as the original UI tests. No host session is needed.
export const AccountMenu = () => null;
export const useConnectAccount = () => ({mutate: () => undefined});
export const toast = { success: () => undefined, error: () => undefined };
export const createPql = () => { throw Error("A test requested network access"); };
