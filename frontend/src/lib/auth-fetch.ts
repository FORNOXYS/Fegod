import { backendUrl } from "@/lib/backend";

export async function authFetch(
  path: string,
  init: RequestInit = {},
): Promise<Response> {
  return fetch(`${backendUrl}${path}`, {
    credentials: "include",
    ...init,
    headers: {
      "Content-Type": "application/json",
      ...(init.headers ?? {}),
    },
  });
}

export async function getMe(): Promise<AuthUser | null> {
  const res = await authFetch("/auth/me");
  if (res.status === 401) return null;
  if (!res.ok) throw new Error(`/auth/me failed: ${res.status}`);
  return (await res.json()) as AuthUser;
}

export async function logout(): Promise<void> {
  await authFetch("/auth/logout", { method: "POST" });
}
