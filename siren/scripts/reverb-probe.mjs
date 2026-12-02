import WebSocket from 'ws';

const key = process.env.REVERB_APP_KEY || 'siren-key';
const channel = process.env.REVERB_CHANNEL || 'status-page.1';
const timeoutMs = Number(process.env.REVERB_TIMEOUT_MS || 20000);

const url = `ws://127.0.0.1:8080/app/${key}?protocol=7&client=js&version=8.4.0&flash=false`;
const socket = new WebSocket(url);

const timer = setTimeout(() => {
    console.error(`timed out after ${timeoutMs}ms waiting for ${channel}`);
    process.exit(1);
}, timeoutMs);

socket.on('open', () => console.log('connected'));

socket.on('message', (raw) => {
    const message = JSON.parse(raw.toString());

    if (message.event === 'pusher:connection_established') {
        const data = JSON.parse(message.data);
        console.log(`socket ${data.socket_id}`);
        socket.send(
            JSON.stringify({
                event: 'pusher:subscribe',
                data: { channel },
            }),
        );
        return;
    }

    if (message.event === 'pusher_internal:subscription_succeeded') {
        console.log(`subscribed ${channel}`);
        return;
    }

    if (message.event === 'IncidentUpdated') {
        console.log(`EVENT ${message.event} ${message.channel}`);
        console.log(String(message.data));
        clearTimeout(timer);
        socket.close();
        process.exit(0);
    }
});

socket.on('error', (error) => {
    console.error(`error: ${error.message}`);
    process.exit(1);
});
