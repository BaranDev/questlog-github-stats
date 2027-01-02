/** What the server says about a login's cards, from its X-Questlog header. */
const KINDS = ["card", "placeholder", "unknown", "busy", "failed", "removed", "error"] as const;
export type Status = (typeof KINDS)[number] | "offline" | "checking";

/** Asks the server for a small card of the login and reads what kind of card came back. */
export async function probe(login: string): Promise<Status> {
  try {
    const r = await fetch(`/${encodeURIComponent(login)}/stats?scale=1&animate=false`, { cache: "no-store" });
    // an answer without a card is not questlog's own, such as an error page on the way
    return KINDS.find((k) => k === r.headers.get("x-questlog")) ?? "offline";
  } catch {
    return "offline";
  }
}
