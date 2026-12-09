import { Form, Head, Link } from '@inertiajs/react';

interface Team {
    id: number;
    name: string;
    slug: string;
}

interface Incident {
    id: number;
    title: string;
    summary: string;
    status: string;
    impact: string;
    started_at: string;
    resolved_at: string | null;
    updated_at: string;
}

interface Props {
    team: Team;
    incidents: Incident[];
    can_update: boolean;
}

export default function Index({ team, incidents, can_update }: Props) {
    return (
        <div className="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
            <Head title={`${team.name} incidents`} />

            <div className="mx-auto max-w-3xl">
                <header className="flex flex-wrap items-center justify-between gap-4 border-b border-zinc-800 pb-4">
                    <div>
                        <p className="text-xs uppercase tracking-widest text-zinc-500">Responder console</p>
                        <h1 className="text-2xl font-semibold">{team.name}</h1>
                    </div>
                    <nav className="flex items-center gap-4 text-sm">
                        <Link href={`/${team.slug}`} className="text-zinc-400 hover:text-white">
                            Public page
                        </Link>
                        <Link href="/app/services" className="text-zinc-400 hover:text-white">
                            Services
                        </Link>
                        <Link href="/app/search" className="text-zinc-400 hover:text-white">
                            Search
                        </Link>
                        <Link href="/app/settings" className="text-zinc-400 hover:text-white">
                            Settings
                        </Link>
                        <a href="/app/audit.csv" className="text-zinc-400 hover:text-white">
                            Audit CSV
                        </a>
                        {can_update && (
                            <Link
                                href="/app/incidents/create"
                                className="rounded bg-emerald-600 px-3 py-1.5 font-medium text-white hover:bg-emerald-500"
                            >
                                Declare incident
                            </Link>
                        )}
                        <Form action="/logout" method="post">
                            <button type="submit" className="text-zinc-400 hover:text-white">
                                Log out
                            </button>
                        </Form>
                    </nav>
                </header>

                {incidents.length === 0 ? (
                    <p className="mt-8 text-zinc-400">No incidents yet. All systems operational.</p>
                ) : (
                    <ul className="mt-6 divide-y divide-zinc-800">
                        {incidents.map((incident) => (
                            <li key={incident.id} className="py-4">
                                <Link href={`/app/incidents/${incident.id}`} className="block group">
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <h2 className="font-medium group-hover:text-emerald-400">{incident.title}</h2>
                                        <span className="text-xs uppercase tracking-wide text-zinc-500">
                                            {incident.status} · {incident.impact}
                                        </span>
                                    </div>
                                    <p className="mt-1 text-sm text-zinc-400">
                                        Started {new Date(incident.started_at).toLocaleString()}
                                        {incident.resolved_at &&
                                            ` · resolved ${new Date(incident.resolved_at).toLocaleString()}`}
                                    </p>
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </div>
    );
}
