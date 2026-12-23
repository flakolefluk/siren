import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { echo } from '@inertiajs/react/echo';
import { configureEcho } from '@laravel/echo-react';

const reverb = (window as Window & { __SIREN_REVERB__?: Record<string, unknown> }).__SIREN_REVERB__;

configureEcho({
    broadcaster: 'reverb',
    namespace: false,
    ...reverb,
});

void createInertiaApp({
    serverHead: true,
    live: echo(),
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
