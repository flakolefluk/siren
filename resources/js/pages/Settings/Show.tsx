import { Form, Head, Link } from '@inertiajs/react';

interface Team {
    id: number;
    name: string;
    slug: string;
    accent_color: string;
    logo_url: string | null;
    support_url: string | null;
}

interface Member {
    membership_id: number;
    user_id: number;
    name: string;
    email: string;
    role: string;
}

interface Props {
    team: Team;
    members: Member[];
    can_manage: boolean;
}

const roles = ['owner', 'admin', 'responder', 'viewer'];

export default function Show({ team, members, can_manage }: Props) {
    return (
        <div className="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
            <Head title={`${team.name} settings`} />

            <div className="mx-auto max-w-3xl space-y-10">
                <header className="flex flex-wrap items-center justify-between gap-4 border-b border-zinc-800 pb-4">
                    <div>
                        <p className="text-xs uppercase tracking-widest text-zinc-500">Responder console</p>
                        <h1 className="text-2xl font-semibold">Settings</h1>
                    </div>
                    <nav className="flex items-center gap-4 text-sm">
                        <Link href="/app/incidents" className="text-zinc-400 hover:text-white">
                            Incidents
                        </Link>
                        <Link href="/app/services" className="text-zinc-400 hover:text-white">
                            Services
                        </Link>
                        <Link href={`/${team.slug}`} className="text-zinc-400 hover:text-white">
                            Public page
                        </Link>
                    </nav>
                </header>

                <section>
                    <h2 className="text-lg font-semibold">Status page branding</h2>
                    <Form action="/app/settings/team" method="post" className="mt-4 space-y-4">
                        {({ errors, processing }) => (
                            <>
                                <label className="block">
                                    <span className="text-sm text-zinc-300">Team name</span>
                                    <input
                                        name="name"
                                        type="text"
                                        defaultValue={team.name}
                                        required
                                        disabled={!can_manage}
                                        className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 disabled:opacity-60"
                                    />
                                </label>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <label className="block">
                                        <span className="text-sm text-zinc-300">Accent color</span>
                                        <input
                                            name="accent_color"
                                            type="color"
                                            defaultValue={team.accent_color}
                                            disabled={!can_manage}
                                            className="mt-1 h-10 w-full rounded border border-zinc-700 bg-zinc-900 disabled:opacity-60"
                                        />
                                    </label>
                                    <label className="block">
                                        <span className="text-sm text-zinc-300">Logo URL</span>
                                        <input
                                            name="logo_url"
                                            type="url"
                                            defaultValue={team.logo_url ?? ''}
                                            disabled={!can_manage}
                                            className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 disabled:opacity-60"
                                        />
                                    </label>
                                </div>
                                <label className="block">
                                    <span className="text-sm text-zinc-300">Support URL</span>
                                    <input
                                        name="support_url"
                                        type="url"
                                        defaultValue={team.support_url ?? ''}
                                        disabled={!can_manage}
                                        className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 disabled:opacity-60"
                                    />
                                </label>
                                {errors.name && <p className="text-sm text-red-400">{errors.name}</p>}
                                {can_manage && (
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded bg-emerald-600 px-4 py-2 font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
                                    >
                                        Save branding
                                    </button>
                                )}
                            </>
                        )}
                    </Form>
                </section>

                <section>
                    <h2 className="text-lg font-semibold">Members</h2>
                    <ul className="mt-4 divide-y divide-zinc-800">
                        {members.map((member) => (
                            <li
                                key={member.membership_id}
                                className="flex flex-wrap items-center justify-between gap-3 py-3"
                            >
                                <div>
                                    <p className="font-medium">{member.name}</p>
                                    <p className="text-xs text-zinc-500">{member.email}</p>
                                </div>
                                {can_manage ? (
                                    <div className="flex items-center gap-2">
                                        <Form
                                            action={`/app/settings/members/${member.membership_id}`}
                                            method="patch"
                                            className="flex items-center gap-2"
                                        >
                                            <select
                                                name="role"
                                                defaultValue={member.role}
                                                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-sm"
                                            >
                                                {roles.map((role) => (
                                                    <option key={role} value={role}>
                                                        {role}
                                                    </option>
                                                ))}
                                            </select>
                                            <button
                                                type="submit"
                                                className="text-sm text-emerald-400 hover:text-emerald-300"
                                            >
                                                Save
                                            </button>
                                        </Form>
                                        <Form action={`/app/settings/members/${member.membership_id}`} method="delete">
                                            <button type="submit" className="text-sm text-red-400 hover:text-red-300">
                                                Remove
                                            </button>
                                        </Form>
                                    </div>
                                ) : (
                                    <span className="text-sm text-zinc-400">{member.role}</span>
                                )}
                            </li>
                        ))}
                    </ul>
                </section>

                {can_manage && (
                    <section>
                        <h2 className="text-lg font-semibold">Add member</h2>
                        <p className="mt-1 text-sm text-zinc-400">The person needs an account first.</p>
                        <Form
                            action="/app/settings/members"
                            method="post"
                            resetOnSuccess
                            className="mt-4 flex flex-wrap items-end gap-3"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <label className="block">
                                        <span className="text-sm text-zinc-300">Email</span>
                                        <input
                                            name="email"
                                            type="email"
                                            required
                                            className="mt-1 rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                        />
                                        {errors.email && <p className="text-sm text-red-400">{errors.email}</p>}
                                    </label>
                                    <label className="block">
                                        <span className="text-sm text-zinc-300">Role</span>
                                        <select
                                            name="role"
                                            defaultValue="responder"
                                            className="mt-1 rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                        >
                                            {roles.map((role) => (
                                                <option key={role} value={role}>
                                                    {role}
                                                </option>
                                            ))}
                                        </select>
                                    </label>
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded bg-emerald-600 px-4 py-2 font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
                                    >
                                        Add member
                                    </button>
                                </>
                            )}
                        </Form>
                    </section>
                )}
            </div>
        </div>
    );
}
