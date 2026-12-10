"use client";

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
import { useListPermissionsQuery } from "@/services/endpoints/admin-endpoints";

export default function PermissionsPage() {
  const { data: permissions = [], isLoading } = useListPermissionsQuery();

  return (
    <div>
      <PageHeader
        title="Permissions"
        description="System-defined permission codenames. Assign them to roles to grant access."
      />

      {isLoading ? (
        <EmptyState message="Loading permissions..." />
      ) : permissions.length === 0 ? (
        <EmptyState message="No permissions seeded." />
      ) : (
        <DataTable>
          <TableHead>
            <Th>Codename</Th>
            <Th>Description</Th>
          </TableHead>
          <TBody>
            {permissions.map((p) => (
              <Tr key={p.id}>
                <Td>
                  <span className="font-mono text-[0.8rem] text-text1">
                    {p.codename}
                  </span>
                </Td>
                <Td className="text-text2 text-[0.8rem]">
                  {p.description ?? "—"}
                </Td>
              </Tr>
            ))}
          </TBody>
        </DataTable>
      )}
    </div>
  );
}
