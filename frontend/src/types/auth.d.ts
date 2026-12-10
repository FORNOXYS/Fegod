interface AuthUser {
  id: number;
  username: string | null;
  email: string | null;
  display_name: string | null;
  avatar_url: string | null;
  is_superuser: boolean;
}

interface AuthErrorBody {
  error: string;
  message: string;
}
