"use client";

import { useMemo, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Modal } from "@/components/admin/modal";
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
import {
  ErrorBanner,
  extractError,
  Field,
  ToggleRow,
} from "@/components/admin/form";
import {
  useCreateUserMutation,
  useDeleteUserMutation,
  useListRolesQuery,
  useListUsersQuery,
  usePatchUserMutation,
  useSetUserRolesMutation,
} from "@/services/endpoints/admin-endpoints";

export default function UsersPage() {
  const { data: users = [], isLoading } = useListUsersQuery();
  const { data: roles = [] } = useListRolesQuery();
  const [editing, setEditing] = useState<AdminUser | null>(null);
  const [creating, setCreating] = useState(false);

  const roleById = useMemo(
    () => Object.fromEntries(roles.map((r) => [r.id, r])),
    [roles],
  );

  return (
    <div>
      <PageHeader
        title="Users"
        description="Manage accounts, role assignments, and superuser status."
        action={
          <Button size="sm" onClick={() => setCreating(true)}>
            <Plus size={12} />
            New user
          </Button>
        }
      />

      {isLoading ? (
        <EmptyState message="Loading users..." />
      ) : users.length === 0 ? (
        <EmptyState message="No users yet — sign in once to seed the first row." />
      ) : (
        <DataTable>
          <TableHead>
            <Th>User</Th>
            <Th>Email</Th>
            <Th>Roles</Th>
            <Th className="w-32">Status</Th>
          </TableHead>
          <TBody>
            {users.map((u) => (
              <Tr key={u.id} onClick={() => setEditing(u)}>
                <Td>
                  <div className="font-syne font-bold text-text1">
                    {u.display_name ?? u.username ?? `#${u.id}`}
                  </div>
                  {u.username && u.display_name !== u.username && (
                    <div className="font-mono text-[0.7rem] text-text3">
                      @{u.username}
                    </div>
                  )}
                </Td>
                <Td className="font-mono text-[0.78rem] text-text2">
                  {u.email ?? "—"}
                </Td>
                <Td>
                  <div className="flex flex-wrap gap-1">
                    {u.role_ids.length === 0 && (
                      <span className="text-text3 font-mono text-[0.7rem]">
                        none
                      </span>
                    )}
                    {u.role_ids.map((rid) => (
                      <Badge key={rid} variant="loop">
                        {roleById[rid]?.name ?? `#${rid}`}
                      </Badge>
                    ))}
                  </div>
                </Td>
                <Td>
                  <div className="flex flex-col gap-1 items-start">
                    {u.is_superuser && (
                      <Badge variant="version">superuser</Badge>
                    )}
                    {!u.is_active && (
                      <Badge variant="paused">disabled</Badge>
                    )}
                  </div>
                </Td>
              </Tr>
            ))}
          </TBody>
        </DataTable>
      )}

      {editing && (
        <EditUserDialog
          user={editing}
          roles={roles}
          onClose={() => setEditing(null)}
        />
      )}
      {creating && (
        <CreateUserDialog
          roles={roles}
          onClose={() => setCreating(false)}
        />
      )}
    </div>
  );
}

function CreateUserDialog({
  roles,
  onClose,
}: {
  roles: AdminRole[];
  onClose: () => void;
}) {
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [email, setEmail] = useState("");
  const [isSuperuser, setIsSuperuser] = useState(false);
  const [roleIds, setRoleIds] = useState<number[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [create, createState] = useCreateUserMutation();

  function toggleRole(id: number) {
    setRoleIds((current) =>
      current.includes(id)
        ? current.filter((r) => r !== id)
        : [...current, id],
    );
  }

  async function save() {
    setError(null);
    try {
      await create({
        username,
        password,
        display_name: displayName.trim() === "" ? null : displayName,
        email: email.trim() === "" ? null : email,
        is_superuser: isSuperuser,
        role_ids: roleIds,
      }).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  return (
    <Modal
      open
      onClose={onClose}
      title="New user"
      description="Create a local account; the user can sign in immediately with username + password."
      footer={
        <>
          <Button variant="elevated" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button size="sm" onClick={save} disabled={createState.isLoading}>
            {createState.isLoading ? "..." : "Create"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <ErrorBanner message={error} />
        <Field label="Username">
          <Input
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            autoComplete="off"
          />
        </Field>
        <Field
          label="Password"
          hint="At least 8 characters. The user can change this themselves later."
        >
          <Input
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="new-password"
            minLength={8}
          />
        </Field>
        <Field label="Display name">
          <Input
            value={displayName}
            onChange={(e) => setDisplayName(e.target.value)}
          />
        </Field>
        <Field label="Email">
          <Input
            type="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
          />
        </Field>
        <ToggleRow
          label="Superuser"
          description="Bypasses every permission check."
          checked={isSuperuser}
          onChange={setIsSuperuser}
        />
        {roles.length > 0 && (
          <div>
            <div className="text-[0.78rem] font-syne font-bold text-text1 mb-2">
              Roles
            </div>
            <div className="flex flex-col gap-1">
              {roles.map((r) => (
                <label
                  key={r.id}
                  className="flex items-center gap-2.5 px-3 py-2 rounded-[8px] hover:bg-elevated cursor-pointer"
                >
                  <input
                    type="checkbox"
                    checked={roleIds.includes(r.id)}
                    onChange={() => toggleRole(r.id)}
                    className="accent-accent"
                  />
                  <div>
                    <div className="text-[0.82rem] text-text1 font-syne font-bold">
                      {r.name}
                    </div>
                    {r.description && (
                      <div className="text-[0.72rem] text-text3">
                        {r.description}
                      </div>
                    )}
                  </div>
                </label>
              ))}
            </div>
          </div>
        )}
      </div>
    </Modal>
  );
}

function EditUserDialog({
  user,
  roles,
  onClose,
}: {
  user: AdminUser;
  roles: AdminRole[];
  onClose: () => void;
}) {
  const [displayName, setDisplayName] = useState(user.display_name ?? "");
  const [email, setEmail] = useState(user.email ?? "");
  const [isActive, setIsActive] = useState(user.is_active);
  const [isSuperuser, setIsSuperuser] = useState(user.is_superuser);
  const [roleIds, setRoleIds] = useState<number[]>(user.role_ids);
  const [error, setError] = useState<string | null>(null);
  const [patch, patchState] = usePatchUserMutation();
  const [setRoles, setRolesState] = useSetUserRolesMutation();
  const [del, delState] = useDeleteUserMutation();
  const saving = patchState.isLoading || setRolesState.isLoading;

  function toggleRole(id: number) {
    setRoleIds((current) =>
      current.includes(id)
        ? current.filter((r) => r !== id)
        : [...current, id],
    );
  }

  async function save() {
    setError(null);
    try {
      await patch({
        id: user.id,
        body: {
          display_name: displayName.trim() === "" ? null : displayName,
          email: email.trim() === "" ? null : email,
          is_active: isActive,
          is_superuser: isSuperuser,
        },
      }).unwrap();
      await setRoles({ id: user.id, role_ids: roleIds }).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  async function handleDelete() {
    if (
      !confirm(
        `Delete user "${user.display_name ?? user.username ?? user.id}"? This cannot be undone.`,
      )
    )
      return;
    setError(null);
    try {
      await del(user.id).unwrap();
      onClose();
    } catch (e) {
      setError(extractError(e));
    }
  }

  return (
    <Modal
      open
      onClose={onClose}
      title={`Edit ${user.display_name ?? user.username ?? `user #${user.id}`}`}
      description={`User #${user.id}`}
      footer={
        <>
          <Button
            variant="destructive"
            size="sm"
            onClick={handleDelete}
            disabled={saving || delState.isLoading}
          >
            <Trash2 size={11} />
            Delete
          </Button>
          <div className="flex-1" />
          <Button
            variant="elevated"
            size="sm"
            onClick={onClose}
            disabled={saving}
          >
            Cancel
          </Button>
          <Button size="sm" onClick={save} disabled={saving}>
            {saving ? "..." : "Save"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <ErrorBanner message={error} />
        <Field label="Display name">
          <Input
            value={displayName}
            onChange={(e) => setDisplayName(e.target.value)}
          />
        </Field>
        <Field label="Email">
          <Input
            type="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
          />
        </Field>
        <ToggleRow
          label="Active"
          description="Disabled users cannot sign in or maintain a session."
          checked={isActive}
          onChange={setIsActive}
        />
        <ToggleRow
          label="Superuser"
          description="Bypasses every permission check."
          checked={isSuperuser}
          onChange={setIsSuperuser}
        />
        <div>
          <div className="text-[0.78rem] font-syne font-bold text-text1 mb-2">
            Roles
          </div>
          <div className="flex flex-col gap-1">
            {roles.length === 0 && (
              <span className="text-text3 font-mono text-[0.78rem]">
                No roles defined yet — go to Roles to create one.
              </span>
            )}
            {roles.map((r) => (
              <label
                key={r.id}
                className="flex items-center gap-2.5 px-3 py-2 rounded-[8px] hover:bg-elevated cursor-pointer"
              >
                <input
                  type="checkbox"
                  checked={roleIds.includes(r.id)}
                  onChange={() => toggleRole(r.id)}
                  className="accent-accent"
                />
                <div>
                  <div className="text-[0.82rem] text-text1 font-syne font-bold">
                    {r.name}
                  </div>
                  {r.description && (
                    <div className="text-[0.72rem] text-text3">
                      {r.description}
                    </div>
                  )}
                </div>
              </label>
            ))}
          </div>
        </div>
      </div>
    </Modal>
  );
}

