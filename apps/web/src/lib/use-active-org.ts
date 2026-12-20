"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { createClient } from "@/lib/supabase/client";

export interface Organisation {
  id: string;
  name: string;
  slug: string;
  legal_name: string | null;
  org_type: string;
  country_code: string;
  business_email: string | null;
  website: string | null;
  iec_code: string | null;
  eori_number: string | null;
}

const STORAGE_KEY = "tradebridge_active_org_id";

export async function getAccessToken(): Promise<string | undefined> {
  const supabase = createClient();
  const {
    data: { session },
  } = await supabase.auth.getSession();
  return session?.access_token;
}

export function useActiveOrg() {
  const [orgs, setOrgs] = useState<Organisation[]>([]);
  const [activeOrgId, setActiveOrgIdState] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const setActiveOrgId = useCallback((id: string) => {
    setActiveOrgIdState(id);
    if (typeof window !== "undefined" && id) {
      window.localStorage.setItem(STORAGE_KEY, id);
    }
  }, []);

  const reload = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const token = await getAccessToken();
      if (!token) {
        setOrgs([]);
        setLoading(false);
        return;
      }
      const list = await apiFetch<Organisation[]>("/v1/organisations", {
        accessToken: token,
      });
      setOrgs(list);
      if (list.length > 0) {
        const saved =
          typeof window !== "undefined"
            ? window.localStorage.getItem(STORAGE_KEY)
            : null;
        const validSaved = saved && list.some((o) => o.id === saved) ? saved : null;
        setActiveOrgIdState((prev) => {
          const next = validSaved || (prev && list.some((o) => o.id === prev) ? prev : list[0].id);
          if (typeof window !== "undefined" && next) {
            window.localStorage.setItem(STORAGE_KEY, next);
          }
          return next;
        });
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load organisations");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  const activeOrg = orgs.find((o) => o.id === activeOrgId) ?? null;

  return { orgs, activeOrg, activeOrgId, setActiveOrgId, loading, error, reload };
}
