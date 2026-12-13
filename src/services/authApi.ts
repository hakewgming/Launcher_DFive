import { LAUNCHER_CONFIG } from "@/config/launcher.config";
import type { UserProfile } from "@/types/launcher";

const STORAGE_KEY = "dfive_auth_session_v1";

export function loadSavedSession(): UserProfile | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return null;
    return JSON.parse(raw) as UserProfile;
  } catch {
    return null;
  }
}

export function saveSession(user: UserProfile, remember: boolean): void {
  if (remember) {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(user));
  } else {
    sessionStorage.setItem(STORAGE_KEY, JSON.stringify(user));
  }
}

export function clearSession(): void {
  localStorage.removeItem(STORAGE_KEY);
  sessionStorage.removeItem(STORAGE_KEY);
}

/**
 * Authenticates against your custom backend API (Username/Password).
 * If LAUNCHER_CONFIG.authApi.baseUrl is empty, runs in Demo Mode so you can test the UI immediately.
 */
export async function loginWithCredentials(
  username: string,
  password: string
): Promise<UserProfile> {
  const baseUrl = LAUNCHER_CONFIG.authApi.baseUrl.trim();

  if (!baseUrl) {
    // Built-in Demo Mode until your custom auth backend is connected
    await new Promise((resolve) => setTimeout(resolve, 450));
    const cleanName = username.trim();
    return {
      id: `demo_${Date.now()}`,
      username: cleanName,
      displayName: cleanName,
      role: "Citizen • VIP",
      token: `demo_jwt_${btoa(cleanName)}`,
      isDemo: true,
    };
  }

  const endpoint = `${baseUrl.replace(/\/$/, "")}${LAUNCHER_CONFIG.authApi.loginPath}`;
  const response = await fetch(endpoint, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      Accept: "application/json",
    },
    body: JSON.stringify({ username, password }),
  });

  if (!response.ok) {
    let errMsg = `HTTP ${response.status}`;
    try {
      const body = await response.json();
      if (body?.message) errMsg = body.message;
    } catch {
      // ignore parse failure
    }
    throw new Error(errMsg);
  }

  const data = await response.json();
  const user = data.user ?? data;

  return {
    id: String(user.id ?? username),
    username: String(user.username ?? username),
    displayName: String(user.displayName ?? user.username ?? username),
    role: String(user.role ?? "Member"),
    avatarUrl: user.avatarUrl,
    token: String(data.token ?? data.accessToken ?? ""),
    isDemo: false,
  };
}
