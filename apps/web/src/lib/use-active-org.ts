"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { createClient } from "@/lib/supabase/client";

export interface Organisation {
  id: string;
  name: string;
  org_type: string;
  country_code: string;
  iec_code: string | null;
  eori_number: string | null;
}

export async function getAccessToken(): Promise<string | undefined> {
  const supabase = createClient();
  const {
    data: { session },
  } = await supabase.auth.getSession();
  return session?.access_token;
}

export function useActiveOrg() {
  const [orgs, setOrgs] = useState<Organisation[]>([]);
  const [activeOrgId, setActiveOrgId] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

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
      const list = await apiFetch<Organisation[]>("/api/v1/organisations", {
        accessToken: token,
      });
      setOrgs(list);
      if (list.length > 0) {
        setActiveOrgId((prev) => prev || list[0].id);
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

  return { orgs, activeOrgId, setActiveOrgId, loading, error, reload };
}
