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
    services: Service[];
    can_update: boolean;
}

export default function Index({ team, services, can_update }: Props) {
    return (
        <div className="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
            <Head title={`${team.name} services`} />

            <div className="mx-auto max-w-3xl">
                <header className="flex flex-wrap items-center justify-between gap-4 border-b border-zinc-800 pb-4">
                    <div>
                        <p className="text-xs uppercase tracking-widest text-zinc-500">Responder console</p>
                        <h1 className="text-2xl font-semibold">Services</h1>
                    </div>
                    <nav className="flex items-center gap-4 text-sm">
                        <Link href="/app/incidents" className="text-zinc-400 hover:text-white">
                            Incidents
                        </Link>
                        <Link href={`/${team.slug}`} className="text-zinc-400 hover:text-white">
                            Public page
                        </Link>
                        <Link href="/app/settings" className="text-zinc-400 hover:text-white">
                            Settings
                        </Link>
                        {can_update && (
                            <Link
                                href="/app/services/create"
                                className="rounded bg-emerald-600 px-3 py-1.5 font-medium text-white hover:bg-emerald-500"
                            >
                                Add service
                            </Link>
                        )}
                    </nav>
                </header>

                {services.length === 0 ? (
                    <p className="mt-8 text-zinc-400">No services yet.</p>
                ) : (
                    <ul className="mt-6 divide-y divide-zinc-800">
                        {services.map((service) => (
                            <li key={service.id} className="flex items-center justify-between gap-4 py-4">
                                <div>
                                    <p className="font-medium">
                                        {service.name}{' '}
                                        <span className="ml-2 text-xs uppercase tracking-wide text-zinc-500">
                                            {service.status}
                                        </span>
                                    </p>
                                    <p className="text-xs text-zinc-500">
                                        Position {service.position}
                                        {service.group_name && ` · ${service.group_name}`}
                                    </p>
                                </div>
                                {can_update && (
                                    <div className="flex items-center gap-4 text-sm">
                                        <Link
                                            href={`/app/services/${service.id}/edit`}
                                            className="text-emerald-400 hover:text-emerald-300"
                                        >
                                            Edit
                                        </Link>
                                        <Form action={`/app/services/${service.id}`} method="delete">
                                            <button type="submit" className="text-red-400 hover:text-red-300">
                                                Delete
                                            </button>
                                        </Form>
                                    </div>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </div>
    );
}
