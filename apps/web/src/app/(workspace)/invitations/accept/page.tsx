"use client";

import { Suspense, useState } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken } from "@/lib/use-active-org";

function AcceptInvitationInner() {
  const router = useRouter();
  const searchParams = useSearchParams();
  const [token, setToken] = useState(searchParams.get("token") ?? "");
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  async function handleAccept(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setSuccess(null);
    setLoading(true);
    try {
      const accessToken = await getAccessToken();
      const res = await apiFetch<{ organisation_id: string; role: string }>(
        "/v1/invitations/accept",
        {
          method: "POST",
          accessToken,
          body: JSON.stringify({ token: token.trim() }),
        }
      );
      if (typeof window !== "undefined") {
        window.localStorage.setItem(
          "tradebridge_active_org_id",
          res.organisation_id
        );
      }
      setSuccess(`Joined organisation as ${res.role}. Redirecting...`);
      setTimeout(() => {
        router.push("/dashboard");
        router.refresh();
      }, 800);
    } catch (err) {
      setError(
        err instanceof Error
          ? err.message
          : "Could not accept invitation (expired, revoked, invalid, or already used)."
      );
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="mx-auto max-w-lg rounded-lg border border-slate-200 bg-white p-6">
      <h1 className="text-xl font-semibold text-slate-900">
        Accept Organisation Invitation
      </h1>
      <p className="mt-1 text-sm text-slate-600">
        Confirm your invitation token to join the workspace.
      </p>

      <form onSubmit={handleAccept} className="mt-5 space-y-4">
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Invitation Token
          </label>
          <input
            type="text"
            required
            value={token}
            onChange={(e) => setToken(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>

        {error && (
          <p className="rounded-md bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
        {success && (
          <p className="rounded-md bg-emerald-50 px-3 py-2 text-xs text-emerald-700">
            {success}
          </p>
        )}

        <button
          type="submit"
          disabled={loading}
          className="w-full rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
        >
          {loading ? "Accepting..." : "Accept Invitation"}
        </button>
      </form>
    </div>
  );
}

export default function AcceptInvitationPage() {
  return (
    <Suspense fallback={<p className="text-sm text-slate-500">Loading...</p>}>
      <AcceptInvitationInner />
    </Suspense>
  );
}
