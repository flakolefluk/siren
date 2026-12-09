import { Form, Head, Link } from '@inertiajs/react';

interface Team {
    id: number;
    name: string;
    slug: string;
}

interface Service {
    id: number;
    name: string;
    status: string;
    position: number;
    group_name: string | null;
}

interface Props {
    team: Team;
    service: Service;
}

export default function Edit({ team, service }: Props) {
    return (
        <div className="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
            <Head title={`Edit ${service.name} · ${team.name}`} />

            <div className="mx-auto max-w-xl">
                <header className="border-b border-zinc-800 pb-4">
                    <Link href="/app/services" className="text-sm text-zinc-400 hover:text-white">
                        ← Services
                    </Link>
                    <h1 className="mt-2 text-2xl font-semibold">Edit service</h1>
                </header>

                <Form action={`/app/services/${service.id}`} method="patch" className="mt-6 space-y-5">
                    {({ errors, processing }) => (
                        <>
                            <label className="block">
                                <span className="text-sm text-zinc-300">Name</span>
                                <input
                                    name="name"
                                    type="text"
                                    defaultValue={service.name}
                                    required
                                    className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                />
                                {errors.name && <p className="mt-1 text-sm text-red-400">{errors.name}</p>}
                            </label>

                            <label className="block">
                                <span className="text-sm text-zinc-300">Status</span>
                                <select
                                    name="status"
                                    defaultValue={service.status}
                                    className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                >
                                    <option value="operational">Operational</option>
                                    <option value="degraded">Degraded</option>
                                    <option value="major_outage">Major outage</option>
                                    <option value="maintenance">Maintenance</option>
                                </select>
                            </label>

                            <label className="block">
                                <span className="text-sm text-zinc-300">Position</span>
                                <input
                                    name="position"
                                    type="number"
                                    defaultValue={service.position}
                                    className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                />
                            </label>

                            <label className="block">
                                <span className="text-sm text-zinc-300">Group (optional)</span>
                                <input
                                    name="group_name"
                                    type="text"
                                    defaultValue={service.group_name ?? ''}
                                    className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                />
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-emerald-600 px-4 py-2 font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
                            >
                                {processing ? 'Saving…' : 'Save service'}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
