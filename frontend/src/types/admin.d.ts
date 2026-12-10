interface AdminUser {
  id: number;
  username: string | null;
  email: string | null;
  display_name: string | null;
  avatar_url: string | null;
  is_active: boolean;
  is_superuser: boolean;
  role_ids: number[];
}

interface AdminUserPatch {
  display_name?: string | null;
  email?: string | null;
  is_active?: boolean;
  is_superuser?: boolean;
}

interface AdminUserCreate {
  username: string;
  password: string;
  display_name?: string | null;
  email?: string | null;
  is_active?: boolean;
  is_superuser?: boolean;
  role_ids?: number[];
}

interface AdminRole {
  id: number;
  name: string;
  description: string | null;
  permission_ids: number[];
}

interface AdminRoleCreate {
  name: string;
  description?: string | null;
}

interface AdminRolePatch {
  name?: string;
  description?: string | null;
}

interface AdminPermission {
  id: number;
  codename: string;
  description: string | null;
}

type JsonValue =
  | string
  | number
  | boolean
  | null
  | JsonValue[]
  | { [k: string]: JsonValue };

interface AdminFlag {
  id: number;
  key: string;
  enabled: boolean;
  description: string | null;
  payload: JsonValue | null;
  updated_by_user_id: number | null;
  updated_at: string;
}

interface AdminFlagCreate {
  key: string;
  enabled?: boolean;
  description?: string | null;
  payload?: JsonValue | null;
}

interface AdminFlagPatch {
  enabled?: boolean;
  description?: string | null;
  payload?: JsonValue | null;
}

interface AdminSetting {
  id: number;
  key: string;
  value: JsonValue;
  description: string | null;
  updated_by_user_id: number | null;
  updated_at: string;
}

interface AdminSettingCreate {
  key: string;
  value: JsonValue;
  description?: string | null;
}

interface AdminSettingPatch {
  value?: JsonValue;
  description?: string | null;
}

interface AdminAuditEntry {
  id: number;
  user_id: number | null;
  action: string;
  target_type: string;
  target_id: number | null;
  metadata: JsonValue | null;
  created_at: string;
}

interface AdminAuditQuery {
  limit?: number;
  offset?: number;
  target_type?: string;
  action?: string;
  user_id?: number;
}
