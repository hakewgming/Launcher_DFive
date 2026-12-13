import type { UserProfile } from "@/types/launcher";
import { isTauriRuntime } from "@/services/tauriBridge";

const STORAGE_KEY = "dfive_auth_session_v2";

export function loadSavedSession(): UserProfile | null {
  try {
    const raw =
      localStorage.getItem(STORAGE_KEY) ?? sessionStorage.getItem(STORAGE_KEY);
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
 * Production Login:
 * - If authApiUrl is configured -> authenticates against POST {authApiUrl}/auth/login
 * - Otherwise -> authenticates against the encrypted local account store in Rust (accounts.json)
 */
export async function loginWithCredentials(
  username: string,
  password: string,
  authApiUrl: string
): Promise<UserProfile> {
  const baseUrl = authApiUrl.trim();

  if (baseUrl) {
    const endpoint = `${baseUrl.replace(/\/$/, "")}/auth/login`;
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
      role: String(user.role ?? "Citizen"),
      avatarUrl: user.avatarUrl,
      token: String(data.token ?? data.accessToken ?? ""),
    };
  }

  if (!isTauriRuntime()) {
    throw new Error(
      "Chức năng đăng nhập tài khoản chỉ hoạt động trên ứng dụng Desktop DFive Launcher."
    );
  }

  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<UserProfile>("login_local_account", { username, password });
}

/**
 * Production Register:
 * - If authApiUrl is configured -> POST {authApiUrl}/auth/register
 * - Otherwise -> creates a persistent salted SHA-256 account in local accounts.json
 */
export async function registerWithCredentials(
  username: string,
  password: string,
  displayName: string,
  authApiUrl: string
): Promise<UserProfile> {
  const baseUrl = authApiUrl.trim();

  if (baseUrl) {
    const endpoint = `${baseUrl.replace(/\/$/, "")}/auth/register`;
    const response = await fetch(endpoint, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
      },
      body: JSON.stringify({ username, password, displayName }),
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
      displayName: String(user.displayName ?? displayName ?? username),
      role: String(user.role ?? "Citizen"),
      avatarUrl: user.avatarUrl,
      token: String(data.token ?? data.accessToken ?? ""),
    };
  }

  if (!isTauriRuntime()) {
    throw new Error(
      "Chức năng đăng ký tài khoản chỉ hoạt động trên ứng dụng Desktop DFive Launcher."
    );
  }

  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<UserProfile>("register_local_account", {
    username,
    password,
    displayName: displayName.trim() || null,
  });
}
