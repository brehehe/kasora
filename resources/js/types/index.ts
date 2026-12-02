export interface AuthUser {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface WorkspaceSummary {
    id: number;
    name: string;
    slug: string;
    business_type: string;
    industry: string;
    currency: string;
    timezone: string;
    role_name: string;
    role_label: string;
}

export interface WorkspaceContext {
    active_business: WorkspaceSummary;
    businesses: WorkspaceSummary[];
    permissions: string[];
}

export interface SharedProps {
    name: string;
    auth: {
        user: AuthUser | null;
        workspace: WorkspaceContext | null;
    };
    status?: string | null;
    error?: string | null;
    errors?: Record<string, string>;
    [key: string]: unknown;
}
