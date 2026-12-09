import { Head, Link } from '@inertiajs/react';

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
}

interface Props {
    team: Team;
    query: string;
    results: Incident[];
}

export default function Index({ team, query, results }: Props) {
    return (
        <div className="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
            <Head title={`Search · ${team.name}`} />

            <div className="mx-auto max-w-3xl">
                <header className="flex flex-wrap items-center justify-between gap-4 border-b border-zinc-800 pb-4">
                    <div>
                        <p className="text-xs uppercase tracking-widest text-zinc-500">Responder console</p>
                        <h1 className="text-2xl font-semibold">Search incidents</h1>
                    </div>
                    <nav className="flex items-center gap-4 text-sm">
                        <Link href="/app/incidents" className="text-zinc-400 hover:text-white">
                            Incidents
                        </Link>
                        <Link href={`/${team.slug}`} className="text-zinc-400 hover:text-white">
                            Public page
                        </Link>
                    </nav>
                </header>

                <form method="GET" action="/app/search" className="mt-6 flex flex-wrap gap-2">
                    <input
                        name="q"
                        type="search"
                        defaultValue={query}
                        placeholder="Search titles and summaries…"
                        className="min-w-0 flex-1 rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                    />
                    <button
                        type="submit"
                        className="rounded bg-emerald-600 px-4 py-2 font-medium text-white hover:bg-emerald-500"
                    >
                        Search
                    </button>
                </form>

                {query ? (
                    <p className="mt-4 text-sm text-zinc-400">
                        {results.length} result{results.length === 1 ? '' : 's'} for “{query}”
                    </p>
                ) : (
                    <p className="mt-4 text-sm text-zinc-400">Search past incidents to build institutional memory.</p>
                )}

                {results.length > 0 && (
                    <ul className="mt-4 divide-y divide-zinc-800">
                        {results.map((incident) => (
                            <li key={incident.id} className="py-4">
                                <Link
                                    href={`/app/incidents/${incident.id}`}
                                    className="font-medium hover:text-emerald-400"
                                >
                                    {incident.title}
                                </Link>
                                <p className="mt-1 text-xs text-zinc-500">
                                    {incident.status} · {incident.impact} ·{' '}
                                    {new Date(incident.started_at).toLocaleDateString()}
                                </p>
                                {incident.summary && <p className="mt-1 text-sm text-zinc-400">{incident.summary}</p>}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </div>
    );
}
