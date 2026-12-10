"use client";

import { useState } from "react";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { PageHeader } from "@/components/admin/page-header";
import {
  DataTable,
  EmptyState,
  TBody,
  TableHead,
  Td,
  Th,
  Tr,
} from "@/components/admin/table";
import { useListAuditQuery } from "@/services/endpoints/admin-endpoints";

const PAGE_SIZE = 50;

export default function AuditPage() {
  const [page, setPage] = useState(0);
  const [actionFilter, setActionFilter] = useState("");
  const [targetFilter, setTargetFilter] = useState("");

  const { data: entries = [], isFetching } = useListAuditQuery({
    limit: PAGE_SIZE,
    offset: page * PAGE_SIZE,
    action: actionFilter || undefined,
    target_type: targetFilter || undefined,
  });

  const canGoBack = page > 0;
  const canGoForward = entries.length === PAGE_SIZE;

  return (
    <div>
      <PageHeader
        title="Audit log"
        description="Append-only history of every admin mutation. Newest first."
      />

      <div className="flex gap-2 mb-5 max-[640px]:flex-col">
        <Input
          placeholder="filter by action (e.g. flag.update)"
          value={actionFilter}
          onChange={(e) => {
            setActionFilter(e.target.value);
            setPage(0);
          }}
          className="flex-1"
        />
        <Input
          placeholder="filter by target_type (e.g. flag, user, role)"
          value={targetFilter}
          onChange={(e) => {
            setTargetFilter(e.target.value);
            setPage(0);
          }}
          className="flex-1"
        />
      </div>

      {isFetching && entries.length === 0 ? (
        <EmptyState message="Loading..." />
      ) : entries.length === 0 ? (
        <EmptyState message="No matching entries." />
      ) : (
        <DataTable>
          <TableHead>
            <Th className="w-44">When</Th>
            <Th className="w-20">Actor</Th>
            <Th className="w-40">Action</Th>
            <Th className="w-24">Target</Th>
            <Th>Metadata</Th>
          </TableHead>
          <TBody>
            {entries.map((e) => (
              <Tr key={e.id}>
                <Td className="font-mono text-[0.72rem] text-text2">
                  {new Date(e.created_at).toLocaleString()}
                </Td>
                <Td className="font-mono text-[0.72rem] text-text2">
                  {e.user_id !== null ? `#${e.user_id}` : "—"}
                </Td>
                <Td>
                  <span className="font-mono text-[0.78rem] text-text1">
                    {e.action}
                  </span>
                </Td>
                <Td className="font-mono text-[0.72rem] text-text2">
                  {e.target_type}
                  {e.target_id !== null ? ` #${e.target_id}` : ""}
                </Td>
                <Td className="font-mono text-[0.72rem] text-text3 max-w-md">
                  <span className="block truncate">
                    {e.metadata !== null ? JSON.stringify(e.metadata) : "—"}
                  </span>
                </Td>
              </Tr>
            ))}
          </TBody>
        </DataTable>
      )}

      <div className="flex items-center justify-between mt-5">
        <span className="text-[0.78rem] font-mono text-text3">
          page {page + 1}
        </span>
        <div className="flex gap-2">
          <Button
            variant="elevated"
            size="sm"
            disabled={!canGoBack}
            onClick={() => setPage((p) => Math.max(0, p - 1))}
          >
            <ChevronLeft size={12} />
            Previous
          </Button>
          <Button
            variant="elevated"
            size="sm"
            disabled={!canGoForward}
            onClick={() => setPage((p) => p + 1)}
          >
            Next
            <ChevronRight size={12} />
          </Button>
        </div>
      </div>
    </div>
  );
}
