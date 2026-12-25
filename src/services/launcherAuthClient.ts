const AUTH_TOKEN_KEY = "dfive_auth_token_v1";

export interface AuthUserInfo {
  id: number;
  username: string;
  displayName?: string;
  role?: string;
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

import { isLoopbackUrl } from "@/services/launcherCmsClient";

export type AuthErrorCode =
  | "LOOPBACK_CONFIG"
  | "TIMEOUT"
  | "DNS"
  | "SSL"
  | "NETWORK"
  | "HTTP_401"
  | "HTTP_403"
  | "HTTP_404"
  | "HTTP_5XX"
  | "DB_UNAVAILABLE"
  | "UNKNOWN";

export interface AuthHealthResult {
  ok: boolean;
  url: string;
  latencyMs: number;
  dbOk: boolean;
  isLoopback: boolean;
  errorCode?: AuthErrorCode;
  message: string;
}

function normalizeBase(adminBaseUrl: string): string {
  return adminBaseUrl.replace(/\/+$/, "");
}

function classifyHttpStatus(status: number, serverMsg?: string): {
  code: AuthErrorCode;
  message: string;
} {
  if (status === 401) {
    return {
      code: "HTTP_401",
      message: serverMsg || "Phiên đăng nhập không hợp lệ hoặc đã hết hạn (HTTP 401).",
    };
  }
  if (status === 403) {
    return {
      code: "HTTP_403",
      message: serverMsg || "Máy chủ từ chối yêu cầu truy cập (HTTP 403).",
    };
  }
  if (status === 404) {
    return {
      code: "HTTP_404",
      message:
        serverMsg ||
        "Không tìm thấy endpoint xác thực trên máy chủ (HTTP 404). Hãy cập nhật DFive FXServer Manager trên VPS.",
    };
  }
  if (status === 503) {
    return {
      code: "DB_UNAVAILABLE",
      message:
        serverMsg ||
        "Không thể kết nối cơ sở dữ liệu tài khoản trên máy chủ (HTTP 503).",
    };
  }
  if (status >= 500) {
    return {
      code: "HTTP_5XX",
      message:
        serverMsg ||
        `Máy chủ xác thực gặp lỗi nội bộ (HTTP ${status}). Vui lòng liên hệ Admin.`,
    };
  }
  return {
    code: "UNKNOWN",
    message: serverMsg || `Yêu cầu thất bại (HTTP ${status}).`,
  };
}

function classifyNetworkError(err: unknown, url: string): {
  code: AuthErrorCode;
  message: string;
} {
  const raw = err instanceof Error ? err.message : String(err || "");
  const lower = raw.toLowerCase();

  if (err instanceof DOMException && err.name === "AbortError") {
    return {
      code: "TIMEOUT",
      message: `Máy chủ xác thực (${url}) không phản hồi (hết thời gian chờ). Kiểm tra Firewall cổng 40120 hoặc DFive FXServer Manager trên VPS.`,
    };
  }
  if (isLoopbackUrl(url)) {
    return {
      code: "LOOPBACK_CONFIG",
      message: `Launcher đang trỏ tới địa chỉ nội bộ (${url}) nên máy tính bên ngoài VPS không thể kết nối. Admin cần nhập IP Public hoặc Domain thật trong DFive FXServer Manager > Launcher CMS rồi bấm Publish lên GitHub.`,
    };
  }
  if (
    lower.includes("err_name_not_resolved") ||
    lower.includes("enotfound") ||
    lower.includes("dns")
  ) {
    return {
      code: "DNS",
      message: `Không thể phân giải tên miền máy chủ xác thực (${url}). Vui lòng kiểm tra DNS hoặc kết nối mạng.`,
    };
  }
  if (
    lower.includes("cert") ||
    lower.includes("ssl") ||
    lower.includes("tls") ||
    lower.includes("certificate")
  ) {
    return {
      code: "SSL",
      message: `Kết nối HTTPS tới ${url} không an toàn hoặc chứng chỉ SSL không hợp lệ.`,
    };
  }
  return {
    code: "NETWORK",
    message: `Không thể kết nối tới máy chủ xác thực DFive (${url}). Vui lòng kiểm tra mạng, Firewall cổng 40120 trên VPS hoặc liên hệ Admin.`,
  };
}

async function fetchJsonWithTimeout<T>(
  url: string,
  init: RequestInit,
  timeoutMs = 8000
): Promise<T> {
  const ctrl = new AbortController();
  const timer = window.setTimeout(() => ctrl.abort(), timeoutMs);
  const started = performance.now();
  try {
    const res = await fetch(url, { ...init, signal: ctrl.signal });
    const elapsed = Math.round(performance.now() - started);
    let data: T | null = null;
    try {
      data = (await res.json()) as T;
    } catch {
      data = null;
    }
    if (!res.ok) {
      const serverMsg =
        data && typeof data === "object" && "message" in data
          ? String((data as { message?: unknown }).message || "")
          : "";
      const classified = classifyHttpStatus(res.status, serverMsg || undefined);
      console.warn(
        `[DFive Auth] ${init.method || "GET"} ${url} -> HTTP ${res.status} (${elapsed}ms) [${classified.code}]`
      );
      if (data && typeof data === "object" && "ok" in data) {
        return data;
      }
      throw new Error(classified.message);
    }
    console.info(
      `[DFive Auth] ${init.method || "GET"} ${url} -> HTTP ${res.status} (${elapsed}ms)`
    );
    return data as T;
  } catch (err) {
    const elapsed = Math.round(performance.now() - started);
    if (
      err instanceof Error &&
      (err.message.includes("HTTP ") ||
        err.message.includes("Phiên đăng nhập") ||
        err.message.includes("Máy chủ từ chối"))
    ) {
      throw err;
    }
    const classified = classifyNetworkError(err, url);
    console.warn(
      `[DFive Auth] ${init.method || "GET"} ${url} FAILED (${elapsed}ms) [${classified.code}]`
    );
    throw new Error(classified.message);
  } finally {
    window.clearTimeout(timer);
  }
}

export async function checkAuthServerHealth(
  adminBaseUrl: string
): Promise<AuthHealthResult> {
  const base = normalizeBase(adminBaseUrl);
  const healthUrl = `${base}/api/public/health`;
  const loopback = isLoopbackUrl(base);
  const ctrl = new AbortController();
  const timer = window.setTimeout(() => ctrl.abort(), 6000);
  const started = performance.now();
  try {
    const res = await fetch(healthUrl, {
      method: "GET",
      cache: "no-store",
      signal: ctrl.signal,
    });
    const latencyMs = Math.round(performance.now() - started);
    let data: { ok?: boolean; dbOk?: boolean; message?: string } | null = null;
    try {
      data = (await res.json()) as { ok?: boolean; dbOk?: boolean; message?: string };
    } catch {
      data = null;
    }
    if (res.ok && data?.ok) {
      return {
        ok: true,
        url: base,
        latencyMs,
        dbOk: Boolean(data.dbOk),
        isLoopback: loopback,
        message: loopback
          ? `Kết nối OK (${latencyMs}ms) nhưng đang dùng địa chỉ nội bộ (${base}) — máy bên ngoài VPS sẽ không kết nối được.`
          : `Kết nối máy chủ xác thực & MySQL OK (${latencyMs}ms).`,
      };
    }
    const classified = classifyHttpStatus(res.status, data?.message);
    return {
      ok: false,
      url: base,
      latencyMs,
      dbOk: Boolean(data?.dbOk),
      isLoopback: loopback,
      errorCode: classified.code,
      message: classified.message,
    };
  } catch (err) {
    const latencyMs = Math.round(performance.now() - started);
    const classified = classifyNetworkError(err, base);
    return {
      ok: false,
      url: base,
      latencyMs,
      dbOk: false,
      isLoopback: loopback,
      errorCode: classified.code,
      message: classified.message,
    };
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
