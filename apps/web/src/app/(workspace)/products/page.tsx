"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { Plus } from "lucide-react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";
import { PageHeader } from "@/components/patterns/page-header";
import { StatusBadge } from "@/components/patterns/status-badge";
import { EmptyState } from "@/components/patterns/empty-state";
import { LoadingState } from "@/components/patterns/loading-state";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

interface Product {
  id: string;
  sku: string | null;
  name: string;
  product_category: string | null;
  product_status: string;
  country_of_manufacture: string | null;
  updated_at: string;
}

export default function ProductsPage() {
  const { activeOrgId } = useActiveOrg();
  const [items, setItems] = useState<Product[]>([]);
  const [search, setSearch] = useState("");
  const [status, setStatus] = useState("");
  const [category, setCategory] = useState("");
  const [offset, setOffset] = useState(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const limit = 20;

  const loadProducts = useCallback(async () => {
    if (!activeOrgId) return;
    setLoading(true);
    setError(null);
    try {
      const token = await getAccessToken();
      const params = new URLSearchParams({
        limit: String(limit),
        offset: String(offset),
      });
      if (search.trim()) params.set("search", search.trim());
      if (status) params.set("status", status);
      if (category.trim()) params.set("category", category.trim());

      const res = await apiFetch<{ items: Product[] }>(
        `/v1/organisations/${activeOrgId}/products?${params.toString()}`,
        { accessToken: token }
      );
      setItems(res.items);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load products");
    } finally {
      setLoading(false);
    }
  }, [activeOrgId, search, status, category, offset]);

  useEffect(() => {
    void loadProducts();
  }, [loadProducts]);

  return (
    <div className="space-y-6">
      <PageHeader
        title="Products"
        description="Organisation product catalogue, material composition, specifications, and HS/CN classifications."
        actions={
          <Link href="/products/new">
            <Button size="sm">
              <Plus className="h-4 w-4" />
              New Product
            </Button>
          </Link>
        }
      />

      <Card>
        <CardContent className="grid gap-3 p-4 sm:grid-cols-3">
          <Input
            type="text"
            value={search}
            onChange={(e) => {
              setOffset(0);
              setSearch(e.target.value);
            }}
            placeholder="Search by product name or SKU..."
          />
          <Select
            value={status}
            onChange={(e) => {
              setOffset(0);
              setStatus(e.target.value);
            }}
          >
            <option value="">All statuses</option>
            <option value="ACTIVE">ACTIVE</option>
            <option value="DRAFT">DRAFT</option>
            <option value="ARCHIVED">ARCHIVED</option>
          </Select>
          <Input
            type="text"
            value={category}
            onChange={(e) => {
              setOffset(0);
              setCategory(e.target.value);
            }}
            placeholder="Filter by category..."
          />
        </CardContent>
      </Card>

      {error && <Alert variant="destructive">{error}</Alert>}

      {loading ? (
        <LoadingState rows={5} />
      ) : items.length === 0 ? (
        <EmptyState
          title="No products found"
          description="Add your first textile, apparel, or home furnishing product to manage materials, classifications, and compliance."
          action={
            <Link href="/products/new">
              <Button size="sm">
                <Plus className="h-4 w-4" />
                Add Product
              </Button>
            </Link>
          }
        />
      ) : (
        <Card>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Product</TableHead>
                <TableHead>SKU</TableHead>
                <TableHead>Category</TableHead>
                <TableHead>Origin</TableHead>
                <TableHead>Status</TableHead>
                <TableHead className="text-right">Action</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {items.map((p) => (
                <TableRow key={p.id}>
                  <TableCell className="font-medium">
                    <Link href={`/products/${p.id}`} className="hover:underline">
                      {p.name}
                    </Link>
                  </TableCell>
                  <TableCell className="font-mono text-xs text-[var(--muted-foreground)]">
                    {p.sku ?? "—"}
                  </TableCell>
                  <TableCell>{p.product_category ?? "—"}</TableCell>
                  <TableCell>{p.country_of_manufacture ?? "—"}</TableCell>
                  <TableCell>
                    <StatusBadge status={p.product_status} />
                  </TableCell>
                  <TableCell className="text-right">
                    <Link
                      href={`/products/${p.id}`}
                      className="text-xs font-medium text-[var(--muted-foreground)] hover:text-[var(--foreground)] hover:underline"
                    >
                      Open →
                    </Link>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}

      {items.length > 0 && (
        <div className="flex items-center justify-between text-xs text-[var(--muted-foreground)]">
          <span>Showing {items.length} products</span>
          <div className="flex gap-2">
            <Button
              variant="outline"
              size="sm"
              disabled={offset === 0}
              onClick={() => setOffset(Math.max(0, offset - limit))}
            >
              Previous
            </Button>
            <Button
              variant="outline"
              size="sm"
              disabled={items.length < limit}
              onClick={() => setOffset(offset + limit)}
            >
              Next
            </Button>
          </div>
        </div>
      )}
    </div>
  );
}
