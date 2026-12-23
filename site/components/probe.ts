/** What the server says about a login's cards, from its X-Questlog header. */
export type Status = "card" | "placeholder" | "unknown" | "busy" | "failed" | "error" | "offline" | "checking";

/** Asks the server for a small card of the login and reads what kind of card came back. */
export async function probe(login: string): Promise<Status> {
  try {
    const r = await fetch(`/${encodeURIComponent(login)}/stats?scale=1&animate=false`, { cache: "no-store" });
    return (r.headers.get("x-questlog") as Status | null) ?? "card";
  } catch {
    return "offline";
  }
}
