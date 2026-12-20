"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface MemberView {
  id: string;
  user_id: string;
  full_name: string | null;
  email: string | null;
  role: string;
  status: string;
  joined_at: string;
}

interface PendingInvite {
  id: string;
  email: string;
  role: string;
  expires_at: string;
}

export default function SettingsPage() {
  const { activeOrg, activeOrgId, loading: orgLoading, reload } = useActiveOrg();
  const [name, setName] = useState("");
  const [legalName, setLegalName] = useState("");
  const [countryCode, setCountryCode] = useState("");
  const [businessEmail, setBusinessEmail] = useState("");
  const [website, setWebsite] = useState("");

  const [members, setMembers] = useState<MemberView[]>([]);
  const [invites, setInvites] = useState<PendingInvite[]>([]);
  const [inviteEmail, setInviteEmail] = useState("");
  const [inviteRole, setInviteRole] = useState("MEMBER");
  const [devInviteUrl, setDevInviteUrl] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (activeOrg) {
      setName(activeOrg.name);
      setLegalName(activeOrg.legal_name ?? "");
      setCountryCode(activeOrg.country_code);
      setBusinessEmail(activeOrg.business_email ?? "");
      setWebsite(activeOrg.website ?? "");
    }
  }, [activeOrg]);

  const loadMembersAndInvites = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const [m, inv] = await Promise.all([
        apiFetch<MemberView[]>(`/v1/organisations/${activeOrgId}/members`, {
          accessToken: token,
        }),
        apiFetch<PendingInvite[]>(
          `/v1/organisations/${activeOrgId}/invitations`,
          { accessToken: token }
        ).catch(() => [] as PendingInvite[]),
      ]);
      setMembers(m);
      setInvites(inv);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load members");
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadMembersAndInvites();
  }, [loadMembersAndInvites]);

  async function handleSaveDetails(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) return;
    setError(null);
    setMessage(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}`, {
        method: "PATCH",
        accessToken: token,
        body: JSON.stringify({
          name,
          legal_name: legalName || null,
          country_code: countryCode,
          business_email: businessEmail || null,
          website: website || null,
        }),
      });
      setMessage("Organisation details saved.");
      await reload();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Update failed");
    }
  }

  async function handleArchiveOrg() {
    if (!activeOrgId) return;
    if (
      !window.confirm(
        "Archive this organisation? Members will lose access to this workspace."
      )
    ) {
      return;
    }
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}`, {
        method: "DELETE",
        accessToken: token,
      });
      await reload();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Archive failed");
    }
  }

  async function handleRoleChange(memberId: string, role: string) {
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/members/${memberId}`, {
        method: "PATCH",
        accessToken: token,
        body: JSON.stringify({ role }),
      });
      await loadMembersAndInvites();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Role update failed");
    }
  }

  async function handleRemoveMember(memberId: string) {
    if (!activeOrgId) return;
    if (!window.confirm("Remove this member from the organisation?")) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/members/${memberId}`, {
        method: "DELETE",
        accessToken: token,
      });
      await loadMembersAndInvites();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Remove failed");
    }
  }

  async function handleInvite(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) return;
    setError(null);
    setDevInviteUrl(null);
    try {
      const token = await getAccessToken();
      const res = await apiFetch<{
        invitation: PendingInvite;
        dev_invite_url?: string;
      }>(`/v1/organisations/${activeOrgId}/invitations`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({ email: inviteEmail, role: inviteRole }),
      });
      setInviteEmail("");
      if (res.dev_invite_url) {
        setDevInviteUrl(res.dev_invite_url);
      }
      await loadMembersAndInvites();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Invitation failed");
    }
  }

  async function handleRevokeInvite(inviteId: string) {
    if (!activeOrgId) return;
    if (!window.confirm("Revoke this pending invitation?")) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/invitations/${inviteId}/revoke`,
        { method: "POST", accessToken: token }
      );
      await loadMembersAndInvites();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Revoke failed");
    }
  }

  if (orgLoading) {
    return <p className="text-sm text-slate-500">Loading settings...</p>;
  }

  if (!activeOrg) {
    return (
      <div className="rounded-lg border border-slate-200 bg-white p-6">
        <h1 className="text-xl font-semibold text-slate-900">Settings</h1>
        <p className="mt-2 text-sm text-slate-600">
          You don&apos;t belong to an organisation yet.
        </p>
        <Link
          href="/onboarding"
          className="mt-4 inline-block rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white"
        >
          Create or Join Organisation
        </Link>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">
            Organisation Settings
          </h1>
          <p className="text-sm text-slate-600">
            {activeOrg.name} · {activeOrg.org_type} · {activeOrg.country_code}
          </p>
        </div>
        <button
          type="button"
          onClick={handleArchiveOrg}
          className="rounded-md border border-red-300 px-3 py-1.5 text-xs font-medium text-red-700 hover:bg-red-50"
        >
          Archive Organisation
        </button>
      </div>

      {error && (
        <p className="rounded-md bg-red-50 px-4 py-2 text-xs text-red-700">
          {error}
        </p>
      )}
      {message && (
        <p className="rounded-md bg-emerald-50 px-4 py-2 text-xs text-emerald-700">
          {message}
        </p>
      )}

      <form
        onSubmit={handleSaveDetails}
        className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-2"
      >
        <h2 className="sm:col-span-2 text-sm font-semibold text-slate-900">
          General Details
        </h2>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Name
          </label>
          <input
            type="text"
            required
            value={name}
            onChange={(e) => setName(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Legal Name
          </label>
          <input
            type="text"
            value={legalName}
            onChange={(e) => setLegalName(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Country Code
          </label>
          <input
            type="text"
            maxLength={2}
            required
            value={countryCode}
            onChange={(e) => setCountryCode(e.target.value.toUpperCase())}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Business Email
          </label>
          <input
            type="email"
            value={businessEmail}
            onChange={(e) => setBusinessEmail(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div className="sm:col-span-2">
          <label className="block text-xs font-medium text-slate-700">
            Website
          </label>
          <input
            type="url"
            value={website}
            onChange={(e) => setWebsite(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div className="sm:col-span-2">
          <button
            type="submit"
            className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
          >
            Save Changes
          </button>
        </div>
      </form>

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">Members</h2>
        <table className="mt-3 w-full text-left text-sm">
          <thead className="border-b border-slate-200 text-xs text-slate-500">
            <tr>
              <th className="py-2">Member</th>
              <th className="py-2">Email</th>
              <th className="py-2">Role</th>
              <th className="py-2">Status</th>
              <th className="py-2">Joined</th>
              <th className="py-2 text-right">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {members.map((m) => (
              <tr key={m.id}>
                <td className="py-2 font-medium text-slate-900">
                  {m.full_name || "—"}
                </td>
                <td className="py-2 text-slate-600">{m.email || "—"}</td>
                <td className="py-2">
                  <select
                    value={m.role}
                    onChange={(e) => handleRoleChange(m.id, e.target.value)}
                    className="rounded border border-slate-300 px-2 py-1 text-xs"
                  >
                    <option value="OWNER">OWNER</option>
                    <option value="ADMIN">ADMIN</option>
                    <option value="MEMBER">MEMBER</option>
                    <option value="VIEWER">VIEWER</option>
                  </select>
                </td>
                <td className="py-2 text-xs text-slate-600">{m.status}</td>
                <td className="py-2 text-xs text-slate-500">
                  {new Date(m.joined_at).toLocaleDateString()}
                </td>
                <td className="py-2 text-right">
                  <button
                    type="button"
                    onClick={() => handleRemoveMember(m.id)}
                    className="text-xs text-red-600 hover:underline"
                  >
                    Remove
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="space-y-4 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Invite Team Member
        </h2>
        <form onSubmit={handleInvite} className="flex flex-wrap gap-3">
          <input
            type="email"
            required
            value={inviteEmail}
            onChange={(e) => setInviteEmail(e.target.value)}
            placeholder="colleague@company.com"
            className="flex-1 rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
          <select
            value={inviteRole}
            onChange={(e) => setInviteRole(e.target.value)}
            className="rounded-md border border-slate-300 px-3 py-2 text-sm"
          >
            <option value="ADMIN">ADMIN</option>
            <option value="MEMBER">MEMBER</option>
            <option value="VIEWER">VIEWER</option>
          </select>
          <button
            type="submit"
            className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
          >
            Send Invite
          </button>
        </form>

        {devInviteUrl && (
          <div className="rounded-md bg-amber-50 p-3 text-xs text-amber-800">
            <strong>Dev invite link:</strong>{" "}
            <span className="break-all">{devInviteUrl}</span>
          </div>
        )}

        {invites.length > 0 && (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                <th className="py-2">Email</th>
                <th className="py-2">Role</th>
                <th className="py-2">Expires</th>
                <th className="py-2 text-right">Action</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {invites.map((inv) => (
                <tr key={inv.id}>
                  <td className="py-2 text-slate-900">{inv.email}</td>
                  <td className="py-2 text-xs text-slate-600">{inv.role}</td>
                  <td className="py-2 text-xs text-slate-500">
                    {new Date(inv.expires_at).toLocaleDateString()}
                  </td>
                  <td className="py-2 text-right">
                    <button
                      type="button"
                      onClick={() => handleRevokeInvite(inv.id)}
                      className="text-xs text-red-600 hover:underline"
                    >
                      Revoke
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
