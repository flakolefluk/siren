import WebSocket from 'ws';

const key = process.env.REVERB_APP_KEY || 'siren-key';
const channel = process.env.REVERB_CHANNEL || 'status-page.1';
const target = Number(process.env.CONNECTIONS || 1000);
const timeoutMs = Number(process.env.CONNECT_TIMEOUT_MS || 30000);

const sockets = [];
let connected = 0;
let subscribed = 0;
let failed = 0;

const url = `ws://127.0.0.1:8080/app/${key}?protocol=7&client=js&version=8.4.0&flash=false`;

const timer = setTimeout(() => {
    console.error(`timeout: connected=${connected} subscribed=${subscribed} failed=${failed}`);
    process.exit(1);
}, timeoutMs);

for (let index = 0; index < target; index += 1) {
    const socket = new WebSocket(url, { perMessageDeflate: false });
    sockets.push(socket);

    socket.on('open', () => {
        connected += 1;
        socket.send(
            JSON.stringify({
                event: 'pusher:subscribe',
                data: { channel },
            }),
        );
    });

    socket.on('message', (raw) => {
        const message = JSON.parse(raw.toString());

        if (message.event === 'pusher_internal:subscription_succeeded') {
            subscribed += 1;

            if (subscribed === target) {
                clearTimeout(timer);
                console.log(`subscribed=${subscribed} connected=${connected} failed=${failed}`);

                setTimeout(() => {
                    for (const open of sockets) {
                        open.close();
                    }
                    process.exit(0);
                }, 1000);
            }
        }
    });

    socket.on('error', () => {
        failed += 1;
    });
}
