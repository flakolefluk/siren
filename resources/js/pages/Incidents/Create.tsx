import { Form, Head, Link } from '@inertiajs/react';

interface Team {
    id: number;
    name: string;
    slug: string;
}

interface Props {
    team: Team;
}

export default function Create({ team }: Props) {
    return (
        <div className="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
            <Head title={`Declare incident · ${team.name}`} />

            <div className="mx-auto max-w-xl">
                <header className="border-b border-zinc-800 pb-4">
                    <Link href="/app/incidents" className="text-sm text-zinc-400 hover:text-white">
                        ← Incidents
                    </Link>
                    <h1 className="mt-2 text-2xl font-semibold">Declare incident</h1>
                </header>

                <Form action="/app/incidents" method="post" className="mt-6 space-y-5">
                    {({ errors, processing }) => (
                        <>
                            <label className="block">
                                <span className="text-sm text-zinc-300">Title</span>
                                <input
                                    name="title"
                                    type="text"
                                    required
                                    className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                />
                                {errors.title && <p className="mt-1 text-sm text-red-400">{errors.title}</p>}
                            </label>

                            <label className="block">
                                <span className="text-sm text-zinc-300">Impact</span>
                                <select
                                    name="impact"
                                    defaultValue="minor"
                                    className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                >
                                    <option value="minor">Minor</option>
                                    <option value="major">Major</option>
                                    <option value="critical">Critical</option>
                                </select>
                                {errors.impact && <p className="mt-1 text-sm text-red-400">{errors.impact}</p>}
                            </label>

                            <label className="block">
                                <span className="text-sm text-zinc-300">Summary (optional)</span>
                                <textarea
                                    name="summary"
                                    rows={4}
                                    className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                />
                                {errors.summary && <p className="mt-1 text-sm text-red-400">{errors.summary}</p>}
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-emerald-600 px-4 py-2 font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
                            >
                                {processing ? 'Declaring…' : 'Declare incident'}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
