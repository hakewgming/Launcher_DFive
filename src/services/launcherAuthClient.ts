const AUTH_TOKEN_KEY = "dfive_auth_token_v1";

export interface AuthUserInfo {
  id: number;
  username: string;
  email: string;
  isBanned: boolean;
  banReason: string;
  lastIp: string;
  lastLogin: number;
  createdAt: number;
}

export interface AuthApiResult {
  ok: boolean;
  token?: string;
  user?: AuthUserInfo;
  message?: string;
}

export interface PlayTicketResult {
  ok: boolean;
  bridgeSynced?: boolean;
  message?: string;
  ticket?: {
    accountId: number;
    username: string;
    ip: string;
    expiresAt: number;
  };
}

export function getSavedAuthToken(): string {
  try {
    return localStorage.getItem(AUTH_TOKEN_KEY) || "";
  } catch {
    return "";
  }
}

export function saveAuthToken(token: string): void {
  try {
    if (token) {
      localStorage.setItem(AUTH_TOKEN_KEY, token);
    } else {
      localStorage.removeItem(AUTH_TOKEN_KEY);
    }
  } catch {
    // ignore storage errors
  }
}

export function clearAuthToken(): void {
  saveAuthToken("");
}

function normalizeBase(adminBaseUrl: string): string {
  return adminBaseUrl.replace(/\/+$/, "");
}

async function fetchJsonWithTimeout<T>(
  url: string,
  init: RequestInit,
  timeoutMs = 8000
): Promise<T> {
  const ctrl = new AbortController();
  const timer = window.setTimeout(() => ctrl.abort(), timeoutMs);
  try {
    const res = await fetch(url, { ...init, signal: ctrl.signal });
    const data = (await res.json()) as T;
    return data;
  } catch (err) {
    if (err instanceof DOMException && err.name === "AbortError") {
      throw new Error(
        "Không thể kết nối tới máy chủ xác thực DFive (hết thời gian chờ). Hãy kiểm tra VPS đang bật DFive FXServer Manager và đã mở cổng 40120."
      );
    }
    throw new Error(
      "Không thể kết nối tới máy chủ xác thực DFive. Vui lòng kiểm tra mạng hoặc liên hệ Admin."
    );
  } finally {
    window.clearTimeout(timer);
  }
}

export async function authRegister(
  adminBaseUrl: string,
  username: string,
  password: string,
  email?: string
): Promise<AuthApiResult> {
  const data = await fetchJsonWithTimeout<AuthApiResult>(
    `${normalizeBase(adminBaseUrl)}/api/public/auth/register`,
    {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        username: username.trim(),
        password,
        email: email?.trim() || undefined,
      }),
    }
  );
  if (data.ok && data.token) {
    saveAuthToken(data.token);
  }
  return data;
}

export async function authLogin(
  adminBaseUrl: string,
  username: string,
  password: string
): Promise<AuthApiResult> {
  const data = await fetchJsonWithTimeout<AuthApiResult>(
    `${normalizeBase(adminBaseUrl)}/api/public/auth/login`,
    {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        username: username.trim(),
        password,
      }),
    }
  );
  if (data.ok && data.token) {
    saveAuthToken(data.token);
  }
  return data;
}

export async function authMe(
  adminBaseUrl: string,
  token: string
): Promise<AuthApiResult> {
  if (!token) {
    return { ok: false, message: "Chưa đăng nhập." };
  }
  return fetchJsonWithTimeout<AuthApiResult>(
    `${normalizeBase(adminBaseUrl)}/api/public/auth/me`,
    {
      method: "GET",
      headers: {
        Authorization: `Bearer ${token}`,
      },
    }
  );
}

export async function authLogout(
  adminBaseUrl: string,
  token: string
): Promise<void> {
  clearAuthToken();
  if (!token) return;
  try {
    await fetchJsonWithTimeout<{ ok: boolean }>(
      `${normalizeBase(adminBaseUrl)}/api/public/auth/logout`,
      {
        method: "POST",
        headers: {
          Authorization: `Bearer ${token}`,
        },
      },
      4000
    );
  } catch {
    // local token already cleared
  }
}

export async function authChangePassword(
  adminBaseUrl: string,
  token: string,
  oldPassword: string,
  newPassword: string
): Promise<{ ok: boolean; message: string }> {
  return fetchJsonWithTimeout<{ ok: boolean; message: string }>(
    `${normalizeBase(adminBaseUrl)}/api/public/auth/change-password`,
    {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: `Bearer ${token}`,
      },
      body: JSON.stringify({ oldPassword, newPassword }),
    }
  );
}

export async function authRequestPlayTicket(
  adminBaseUrl: string,
  token: string
): Promise<PlayTicketResult> {
  return fetchJsonWithTimeout<PlayTicketResult>(
    `${normalizeBase(adminBaseUrl)}/api/public/auth/play-ticket`,
    {
      method: "POST",
      headers: {
        Authorization: `Bearer ${token}`,
      },
    }
  );
}
