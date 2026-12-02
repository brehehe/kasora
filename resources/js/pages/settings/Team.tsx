import { Head, router, useForm, usePage } from '@inertiajs/react';
import { Trash2, UserPlus } from 'lucide-react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import type { SharedProps } from '@/types';

interface MemberRow {
    id: number;
    user_id: number | null;
    name: string;
    email: string;
    role_id: number;
    role_name: string;
    role_label: string;
    status: string;
}

interface RoleItem {
    id: number;
    name: string;
    label: string;
}

export default function Team({ members, roles }: { members: MemberRow[]; roles: RoleItem[] }) {
    const { auth } = usePage<SharedProps>().props;
    const canManage = auth.workspace?.permissions.includes('members.manage') ?? false;

    const inviteForm = useForm({
        email: '',
        role_name: 'staff',
    });

    const submitInvite = (e: FormEvent) => {
        e.preventDefault();
        if (!canManage) return;
        inviteForm.post('/settings/team/invite', {
            onSuccess: () => inviteForm.reset('email'),
        });
    };

    const handleRoleChange = (memberId: number, roleName: string) => {
        router.patch(`/settings/team/${memberId}/role`, { role_name: roleName });
    };

    const handleRemove = (member: MemberRow) => {
        if (!window.confirm(`Hapus ${member.email} dari workspace ini?`)) return;
        router.delete(`/settings/team/${member.id}`);
    };

    return (
        <AppShell title="Tim & Peran" subtitle="Kelola anggota workspace dan hak akses mereka">
            <Head title="Tim & Peran — Kasora" />

            <div className="space-y-5">
                {canManage && (
                    <Card>
                        <CardHeader>
                            <CardTitle className="flex items-center gap-2">
                                <UserPlus className="h-5 w-5 text-primary" aria-hidden="true" />
                                Undang Anggota Tim
                            </CardTitle>
                            <CardDescription>
                                Pengguna yang sudah terdaftar akan langsung ditambahkan ke workspace.
                            </CardDescription>
                        </CardHeader>
                        <CardContent>
                            <form
                                onSubmit={submitInvite}
                                className="grid grid-cols-1 gap-3 sm:grid-cols-[1fr_200px_auto] sm:items-end"
                            >
                                <div className="space-y-1.5">
                                    <Label htmlFor="invite-email" required>
                                        Email Anggota
                                    </Label>
                                    <Input
                                        id="invite-email"
                                        type="email"
                                        value={inviteForm.data.email}
                                        onChange={(e) => inviteForm.setData('email', e.target.value)}
                                        placeholder="akuntan@bisnis.id"
                                        required
                                    />
                                    {inviteForm.errors.email && (
                                        <p className="text-xs text-expense">{inviteForm.errors.email}</p>
                                    )}
                                </div>

                                <div className="space-y-1.5">
                                    <Label htmlFor="invite-role" required>
                                        Peran
                                    </Label>
                                    <select
                                        id="invite-role"
                                        value={inviteForm.data.role_name}
                                        onChange={(e) => inviteForm.setData('role_name', e.target.value)}
                                        className="flex min-h-[44px] w-full rounded-[10px] border border-border bg-surface px-3 text-base sm:text-sm text-foreground"
                                    >
                                        {roles.map((r) => (
                                            <option key={r.id} value={r.name}>
                                                {r.label}
                                            </option>
                                        ))}
                                    </select>
                                </div>

                                <Button type="submit" disabled={inviteForm.processing}>
                                    {inviteForm.processing ? 'Mengundang...' : 'Undang'}
                                </Button>
                            </form>
                        </CardContent>
                    </Card>
                )}

                <Card>
                    <CardHeader>
                        <CardTitle>Daftar Anggota ({members.length})</CardTitle>
                    </CardHeader>
                    <CardContent className="divide-y divide-border p-0">
                        {members.map((member) => (
                            <div
                                key={member.id}
                                className="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-6"
                            >
                                <div className="min-w-0">
                                    <div className="flex items-center gap-2">
                                        <p className="truncate font-medium text-foreground">{member.name}</p>
                                        <span className="inline-flex items-center rounded-full bg-surface-muted px-2 py-0.5 text-xs font-medium text-muted-foreground">
                                            {member.status === 'active' ? 'Aktif' : 'Diundang'}
                                        </span>
                                    </div>
                                    <p className="truncate text-sm text-muted-foreground">{member.email}</p>
                                </div>

                                <div className="flex items-center gap-2 shrink-0">
                                    {canManage ? (
                                        <>
                                            <label htmlFor={`role-${member.id}`} className="sr-only">
                                                Peran untuk {member.email}
                                            </label>
                                            <select
                                                id={`role-${member.id}`}
                                                value={member.role_name}
                                                onChange={(e) => handleRoleChange(member.id, e.target.value)}
                                                className="min-h-[44px] rounded-[10px] border border-border bg-surface px-3 text-sm text-foreground"
                                            >
                                                {roles.map((r) => (
                                                    <option key={r.id} value={r.name}>
                                                        {r.label}
                                                    </option>
                                                ))}
                                            </select>
                                            <Button
                                                variant="outline"
                                                size="icon"
                                                aria-label={`Hapus ${member.email}`}
                                                onClick={() => handleRemove(member)}
                                                className="text-expense hover:bg-expense/10"
                                            >
                                                <Trash2 className="h-4 w-4" aria-hidden="true" />
                                            </Button>
                                        </>
                                    ) : (
                                        <span className="text-sm font-medium text-foreground">{member.role_label}</span>
                                    )}
                                </div>
                            </div>
                        ))}
                    </CardContent>
                </Card>
            </div>
        </AppShell>
    );
}
