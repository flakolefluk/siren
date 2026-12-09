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

interface Update {
    id: number;
    status: string;
    body: string;
    is_internal: boolean;
    notify_subscribers: boolean;
    published_at: string;
}

interface AuditEvent {
    id: number;
    action: string;
    subject_type: string;
    subject_id: number;
    metadata: string | null;
    created_at: string;
}

interface Delivery {
    id: number;
    subscription_id: number;
    incident_update_id: number;
    channel: string;
    status: string;
    error: string | null;
    sent_at: string | null;
}

interface Service {
    id: number;
    name: string;
    status: string;
}

interface AffectedService {
    service_id: number;
    name: string;
    status: string;
}

interface Postmortem {
    id: number;
    status: string;
    body: string;
    html: string;
    published_at: string | null;
}

interface Attachment {
    id: number;
    name: string;
    size: number;
    content_type: string | null;
    created_at: string;
}

interface Props {
    team: Team;
    incident: Incident;
    updates: Update[];
    audit_events: AuditEvent[];
    deliveries: Delivery[];
    services: Service[];
    affected_services: AffectedService[];
    postmortem: Postmortem | null;
    attachments: Attachment[];
    similar: Incident[];
    statuses: string[];
    can_update: boolean;
}

export default function Show({
    team,
    incident,
    updates,
    audit_events,
    deliveries,
    services,
    affected_services,
    postmortem,
    attachments,
    similar,
    statuses,
    can_update,
}: Props) {
    return (
        <div className="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
            <Head title={`${incident.title} · ${team.name}`} />

            <div className="mx-auto max-w-3xl">
                <header className="border-b border-zinc-800 pb-4">
                    <Link href="/app/incidents" className="text-sm text-zinc-400 hover:text-white">
                        ← Incidents
                    </Link>
                    <h1 className="mt-2 text-2xl font-semibold">{incident.title}</h1>
                    <p className="mt-1 text-sm text-zinc-400">
                        {incident.status} · {incident.impact} impact · started{' '}
                        {new Date(incident.started_at).toLocaleString()}
                        {incident.resolved_at && ` · resolved ${new Date(incident.resolved_at).toLocaleString()}`}
                    </p>
                    <Link
                        href={`/${team.slug}/incidents/${incident.id}`}
                        className="mt-2 inline-block text-sm text-emerald-400 hover:text-emerald-300"
                    >
                        View public page
                    </Link>
                </header>

                {incident.summary && <p className="mt-4 text-zinc-300">{incident.summary}</p>}

                <section className="mt-8">
                    <h2 className="text-lg font-semibold">Affected services</h2>
                    {affected_services.length === 0 ? (
                        <p className="mt-2 text-sm text-zinc-400">No services marked as affected.</p>
                    ) : (
                        <ul className="mt-4 space-y-2 text-sm">
                            {affected_services.map((service) => (
                                <li
                                    key={service.service_id}
                                    className="flex items-center justify-between gap-4 border-b border-zinc-800 pb-2"
                                >
                                    <span className="text-zinc-300">
                                        {service.name} · {service.status}
                                    </span>
                                    {can_update && (
                                        <Form
                                            action={`/app/incidents/${incident.id}/services/${service.service_id}`}
                                            method="delete"
                                        >
                                            <button type="submit" className="text-xs text-red-400 hover:text-red-300">
                                                Remove
                                            </button>
                                        </Form>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}

                    {can_update && services.length > affected_services.length && (
                        <Form
                            action={`/app/incidents/${incident.id}/services`}
                            method="post"
                            resetOnSuccess
                            className="mt-4 flex flex-wrap items-end gap-3"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <label className="block">
                                        <span className="text-sm text-zinc-300">Service</span>
                                        <select
                                            name="service_id"
                                            className="mt-1 rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                        >
                                            {services
                                                .filter(
                                                    (service) =>
                                                        !affected_services.some(
                                                            (affected) => affected.service_id === service.id,
                                                        ),
                                                )
                                                .map((service) => (
                                                    <option key={service.id} value={service.id}>
                                                        {service.name}
                                                    </option>
                                                ))}
                                        </select>
                                    </label>
                                    <label className="block">
                                        <span className="text-sm text-zinc-300">Status</span>
                                        <select
                                            name="status"
                                            defaultValue="degraded"
                                            className="mt-1 rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                        >
                                            <option value="degraded">Degraded</option>
                                            <option value="major_outage">Major outage</option>
                                            <option value="maintenance">Maintenance</option>
                                            <option value="operational">Operational</option>
                                        </select>
                                    </label>
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded bg-zinc-700 px-3 py-2 text-sm font-medium hover:bg-zinc-600 disabled:opacity-50"
                                    >
                                        Add impact
                                    </button>
                                    {errors.service_id && <p className="text-sm text-red-400">{errors.service_id}</p>}
                                </>
                            )}
                        </Form>
                    )}
                </section>

                <section className="mt-8">
                    <h2 className="text-lg font-semibold">Timeline</h2>
                    {updates.length === 0 ? (
                        <p className="mt-2 text-sm text-zinc-400">No updates yet.</p>
                    ) : (
                        <ol className="mt-4 space-y-4">
                            {updates.map((update) => (
                                <li
                                    key={update.id}
                                    className={`rounded border-l-4 bg-zinc-900 p-4 ${
                                        update.is_internal ? 'border-amber-500' : 'border-emerald-500'
                                    }`}
                                >
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <span className="text-sm font-medium uppercase tracking-wide">
                                            {update.status}
                                        </span>
                                        <span className="text-xs text-zinc-500">
                                            {update.is_internal ? 'Internal note' : 'Public update'}
                                            {!update.notify_subscribers && ' · not notified'}
                                            {' · '}
                                            {new Date(update.published_at).toLocaleString()}
                                        </span>
                                    </div>
                                    <p className="mt-2 whitespace-pre-wrap text-zinc-200">{update.body}</p>
                                </li>
                            ))}
                        </ol>
                    )}
                </section>

                {can_update && statuses.length > 0 && (
                    <section className="mt-8 rounded border border-zinc-800 p-4">
                        <h2 className="text-lg font-semibold">Publish update</h2>
                        <Form
                            action={`/app/incidents/${incident.id}/updates`}
                            method="post"
                            resetOnSuccess
                            className="mt-4 space-y-4"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 sm:grid-cols-2">
                                        <label className="block">
                                            <span className="text-sm text-zinc-300">Status</span>
                                            <select
                                                name="status"
                                                defaultValue={statuses[0]}
                                                className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                            >
                                                {statuses.map((status) => (
                                                    <option key={status} value={status}>
                                                        {status}
                                                    </option>
                                                ))}
                                            </select>
                                            {errors.status && (
                                                <p className="mt-1 text-sm text-red-400">{errors.status}</p>
                                            )}
                                        </label>

                                        <label className="block">
                                            <span className="text-sm text-zinc-300">Visibility</span>
                                            <select
                                                name="is_internal"
                                                defaultValue="false"
                                                className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                            >
                                                <option value="false">Public update</option>
                                                <option value="true">Internal note</option>
                                            </select>
                                        </label>
                                    </div>

                                    <label className="block">
                                        <span className="text-sm text-zinc-300">Message</span>
                                        <textarea
                                            name="body"
                                            rows={4}
                                            required
                                            className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                        />
                                        {errors.body && <p className="mt-1 text-sm text-red-400">{errors.body}</p>}
                                    </label>

                                    <label className="block">
                                        <span className="text-sm text-zinc-300">Notify subscribers</span>
                                        <select
                                            name="notify_subscribers"
                                            defaultValue="true"
                                            className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                        >
                                            <option value="true">Notify subscribers</option>
                                            <option value="false">Do not notify</option>
                                        </select>
                                    </label>

                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded bg-emerald-600 px-4 py-2 font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
                                    >
                                        {processing ? 'Publishing…' : 'Publish update'}
                                    </button>
                                </>
                            )}
                        </Form>
                    </section>
                )}

                <section className="mt-8">
                    <h2 className="text-lg font-semibold">Postmortem</h2>
                    {postmortem ? (
                        <p className="mt-2 text-sm text-zinc-400">
                            Status: {postmortem.status}
                            {postmortem.published_at &&
                                ` · published ${new Date(postmortem.published_at).toLocaleString()}`}
                        </p>
                    ) : (
                        <p className="mt-2 text-sm text-zinc-400">No postmortem written yet.</p>
                    )}

                    {can_update && (
                        <Form
                            action={`/app/incidents/${incident.id}/postmortem`}
                            method="post"
                            className="mt-4 space-y-3"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <textarea
                                        name="body"
                                        rows={10}
                                        defaultValue={postmortem?.body ?? ''}
                                        placeholder="Write the postmortem in Markdown…"
                                        className="w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono text-sm"
                                    />
                                    {errors.body && <p className="text-sm text-red-400">{errors.body}</p>}
                                    <div className="flex flex-wrap items-center gap-3">
                                        <label className="flex items-center gap-2 text-sm text-zinc-300">
                                            <select
                                                name="submit_for_review"
                                                defaultValue="false"
                                                className="rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
                                            >
                                                <option value="false">Save draft</option>
                                                <option value="true">Submit for review</option>
                                            </select>
                                        </label>
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded bg-emerald-600 px-4 py-2 text-sm font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
                                        >
                                            {processing ? 'Saving…' : 'Save postmortem'}
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    )}

                    {can_update && postmortem && postmortem.status !== 'published' && (
                        <Form
                            action={`/app/incidents/${incident.id}/postmortem/publish`}
                            method="post"
                            className="mt-3"
                        >
                            <button
                                type="submit"
                                className="rounded bg-amber-600 px-4 py-2 text-sm font-medium text-white hover:bg-amber-500"
                            >
                                Publish postmortem
                            </button>
                        </Form>
                    )}

                    {postmortem && postmortem.html && (
                        <article
                            className="mt-4 rounded border border-zinc-800 bg-zinc-900 p-4 text-zinc-200"
                            dangerouslySetInnerHTML={{ __html: postmortem.html }}
                        />
                    )}

                    {postmortem && (
                        <div className="mt-6">
                            <h3 className="text-sm font-semibold uppercase tracking-wide text-zinc-400">Attachments</h3>
                            {attachments.length === 0 ? (
                                <p className="mt-2 text-sm text-zinc-500">No attachments yet.</p>
                            ) : (
                                <ul className="mt-2 space-y-2 text-sm">
                                    {attachments.map((attachment) => (
                                        <li
                                            key={attachment.id}
                                            className="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-800 pb-2"
                                        >
                                            <a
                                                href={`/app/attachments/${attachment.id}`}
                                                className="text-emerald-400 hover:text-emerald-300"
                                            >
                                                {attachment.name}
                                            </a>
                                            <span className="text-xs text-zinc-500">
                                                {(attachment.size / 1024).toFixed(1)} KB
                                                {can_update && (
                                                    <Form
                                                        action={`/app/attachments/${attachment.id}`}
                                                        method="delete"
                                                        className="ml-3 inline"
                                                    >
                                                        <button
                                                            type="submit"
                                                            className="text-red-400 hover:text-red-300"
                                                        >
                                                            Remove
                                                        </button>
                                                    </Form>
                                                )}
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            )}

                            {can_update && (
                                <Form
                                    action={`/app/incidents/${incident.id}/postmortem/attachments`}
                                    method="post"
                                    resetOnSuccess
                                    className="mt-3 flex flex-wrap items-center gap-3"
                                >
                                    {({ errors, processing }) => (
                                        <>
                                            <input
                                                type="file"
                                                name="file"
                                                required
                                                className="text-sm text-zinc-300 file:mr-3 file:rounded file:border-0 file:bg-zinc-700 file:px-3 file:py-1.5 file:text-zinc-100"
                                            />
                                            <button
                                                type="submit"
                                                disabled={processing}
                                                className="rounded bg-zinc-700 px-3 py-1.5 text-sm font-medium hover:bg-zinc-600 disabled:opacity-50"
                                            >
                                                Upload
                                            </button>
                                            {errors.file && <p className="text-sm text-red-400">{errors.file}</p>}
                                        </>
                                    )}
                                </Form>
                            )}
                        </div>
                    )}
                </section>

                <section className="mt-8">
                    <h2 className="text-lg font-semibold">Delivery log</h2>
                    {deliveries.length === 0 ? (
                        <p className="mt-2 text-sm text-zinc-400">No deliveries for this incident yet.</p>
                    ) : (
                        <ul className="mt-4 space-y-2 text-sm">
                            {deliveries.map((delivery) => (
                                <li
                                    key={delivery.id}
                                    className="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-800 pb-2"
                                >
                                    <span className="text-zinc-300">
                                        #{delivery.id} · {delivery.channel} · delivery for update #
                                        {delivery.incident_update_id}
                                    </span>
                                    <span className={delivery.status === 'failed' ? 'text-red-400' : 'text-zinc-400'}>
                                        {delivery.status}
                                        {delivery.sent_at && ` · ${new Date(delivery.sent_at).toLocaleString()}`}
                                        {delivery.error && ` · ${delivery.error}`}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                <section className="mt-8">
                    <h2 className="text-lg font-semibold">Similar incidents</h2>
                    {similar.length === 0 ? (
                        <p className="mt-2 text-sm text-zinc-400">No similar incidents found.</p>
                    ) : (
                        <ul className="mt-4 space-y-2 text-sm">
                            {similar.map((other) => (
                                <li key={other.id} className="border-b border-zinc-800 pb-2">
                                    <Link
                                        href={`/app/incidents/${other.id}`}
                                        className="text-emerald-400 hover:text-emerald-300"
                                    >
                                        {other.title}
                                    </Link>
                                    <span className="ml-2 text-xs text-zinc-500">
                                        {other.status} · {other.impact} ·{' '}
                                        {new Date(other.started_at).toLocaleDateString()}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                <section className="mt-8">
                    <h2 className="text-lg font-semibold">Audit trail</h2>
                    {audit_events.length === 0 ? (
                        <p className="mt-2 text-sm text-zinc-400">No audit events yet.</p>
                    ) : (
                        <ul className="mt-4 space-y-2 text-sm">
                            {audit_events.map((event) => (
                                <li
                                    key={event.id}
                                    className="flex items-center justify-between gap-4 border-b border-zinc-800 pb-2"
                                >
                                    <span className="text-zinc-300">{event.action}</span>
                                    <span className="text-xs text-zinc-500">
                                        {new Date(event.created_at).toLocaleString()}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </div>
    );
}
