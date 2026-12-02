import { Head, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { AppShell } from '@/layouts/AppShell';
import type { SharedProps } from '@/types';

export default function Profile() {
    const { auth } = usePage<SharedProps>().props;
    const user = auth.user;

    const profileForm = useForm({
        name: user?.name ?? '',
    });

    const passwordForm = useForm({
        current_password: '',
        password: '',
        password_confirmation: '',
    });

    const submitProfile = (e: FormEvent) => {
        e.preventDefault();
        profileForm.patch('/settings/profile');
    };

    const submitPassword = (e: FormEvent) => {
        e.preventDefault();
        passwordForm.patch('/settings/password', {
            onSuccess: () => passwordForm.reset(),
        });
    };

    return (
        <AppShell title="Profil & Keamanan" subtitle="Kelola informasi akun dan kata sandi Anda">
            <Head title="Profil Saya — Kasora" />

            <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle>Informasi Pribadi</CardTitle>
                        <CardDescription>Perbarui nama tampilan akun Anda di seluruh workspace.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submitProfile} className="space-y-4">
                            <div className="space-y-1.5">
                                <Label htmlFor="profile-name" required>
                                    Nama Lengkap
                                </Label>
                                <Input
                                    id="profile-name"
                                    value={profileForm.data.name}
                                    onChange={(e) => profileForm.setData('name', e.target.value)}
                                    required
                                />
                                {profileForm.errors.name && (
                                    <p className="text-xs text-expense">{profileForm.errors.name}</p>
                                )}
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="profile-email">Email</Label>
                                <Input id="profile-email" value={user?.email ?? ''} disabled />
                            </div>

                            <Button type="submit" disabled={profileForm.processing}>
                                {profileForm.processing ? 'Menyimpan...' : 'Simpan Profil'}
                            </Button>
                        </form>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Ubah Kata Sandi</CardTitle>
                        <CardDescription>
                            Mengubah kata sandi akan mengeluarkan sesi aktif di perangkat lain.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <form onSubmit={submitPassword} className="space-y-4">
                            <div className="space-y-1.5">
                                <Label htmlFor="current_password" required>
                                    Kata Sandi Saat Ini
                                </Label>
                                <Input
                                    id="current_password"
                                    type="password"
                                    autoComplete="current-password"
                                    value={passwordForm.data.current_password}
                                    onChange={(e) => passwordForm.setData('current_password', e.target.value)}
                                    required
                                />
                                {passwordForm.errors.current_password && (
                                    <p className="text-xs text-expense">{passwordForm.errors.current_password}</p>
                                )}
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="new_password" required>
                                    Kata Sandi Baru
                                </Label>
                                <Input
                                    id="new_password"
                                    type="password"
                                    autoComplete="new-password"
                                    value={passwordForm.data.password}
                                    onChange={(e) => passwordForm.setData('password', e.target.value)}
                                    required
                                />
                                {passwordForm.errors.password && (
                                    <p className="text-xs text-expense">{passwordForm.errors.password}</p>
                                )}
                            </div>

                            <div className="space-y-1.5">
                                <Label htmlFor="password_confirmation" required>
                                    Konfirmasi Kata Sandi Baru
                                </Label>
                                <Input
                                    id="password_confirmation"
                                    type="password"
                                    autoComplete="new-password"
                                    value={passwordForm.data.password_confirmation}
                                    onChange={(e) => passwordForm.setData('password_confirmation', e.target.value)}
                                    required
                                />
                            </div>

                            <Button type="submit" disabled={passwordForm.processing}>
                                {passwordForm.processing ? 'Memperbarui...' : 'Perbarui Kata Sandi'}
                            </Button>
                        </form>
                    </CardContent>
                </Card>
            </div>
        </AppShell>
    );
}
