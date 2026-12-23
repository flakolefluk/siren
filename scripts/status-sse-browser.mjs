import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import http from 'node:http';
import { tmpdir } from 'node:os';
import path from 'node:path';

// Browser harness for the public status page SSE/reconnect/polling behavior.
// It proxies the real status page from SIREN_BASE_URL and controls /events and
// /status-version so headless Chrome exercises the page's inline script.

const upstream = (process.env.SIREN_BASE_URL || 'http://127.0.0.1:8000').replace(/\/$/, '');
const statusPath = process.env.SIREN_STATUS_PATH || '/';
const pathBase = statusPath === '/' ? '' : statusPath.replace(/\/$/, '');
const eventsPath = `${pathBase}/events`;
const versionPath = `${pathBase}/status-version`;

function findChrome() {
    if (process.env.CHROME_PATH) {
        return process.env.CHROME_PATH;
    }

    const candidates = [
        '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
        '/Applications/Chromium.app/Contents/MacOS/Chromium',
        '/usr/bin/google-chrome',
        '/usr/bin/google-chrome-stable',
        '/usr/bin/chromium',
        '/usr/bin/chromium-browser',
    ];

    return candidates.find((candidate) => existsSync(candidate)) || null;
}

function sleep(ms) {
    return new Promise((resolve) => setTimeout(resolve, ms));
}

async function waitUntil(predicate, label, timeoutMs = 10000) {
    const started = Date.now();

    while (Date.now() - started < timeoutMs) {
        if (await predicate()) {
            return;
        }
        await sleep(25);
    }

    throw new Error(`timed out after ${timeoutMs}ms waiting for ${label}`);
}

function assert(condition, message) {
    if (!condition) {
        throw new Error(message);
    }
}

class Cdp {
    constructor(url) {
        this.nextId = 1;
        this.pending = new Map();
        this.ws = new WebSocket(url);
        this.ws.addEventListener('message', (event) => {
            const message = JSON.parse(event.data);
            if (!message.id) {
                return;
            }

            const pending = this.pending.get(message.id);
            if (!pending) {
                return;
            }

            this.pending.delete(message.id);
            if (message.error) {
                pending.reject(new Error(`${pending.method}: ${message.error.message}`));
            } else {
                pending.resolve(message.result);
            }
        });
    }

    connect() {
        return new Promise((resolve, reject) => {
            this.ws.addEventListener('open', () => resolve(), { once: true });
            this.ws.addEventListener('error', () => reject(new Error('failed to connect to Chrome DevTools')), {
                once: true,
            });
        });
    }

    send(method, params = {}, sessionId) {
        const id = this.nextId++;
        const payload = { id, method, params };
        if (sessionId) {
            payload.sessionId = sessionId;
        }

        return new Promise((resolve, reject) => {
            this.pending.set(id, { resolve, reject, method });
            this.ws.send(JSON.stringify(payload));
        });
    }

    close() {
        this.ws.close();
    }
}

async function launchChrome(binary, profileDir) {
    const chrome = spawn(
        binary,
        [
            '--headless=new',
            '--disable-gpu',
            '--no-first-run',
            '--no-default-browser-check',
            '--disable-background-networking',
            '--disable-component-update',
            `--user-data-dir=${profileDir}`,
            '--remote-debugging-port=0',
            'about:blank',
        ],
        { stdio: ['ignore', 'ignore', 'pipe'] },
    );

    let stderr = '';
    const wsUrl = await new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error(`Chrome did not expose DevTools: ${stderr}`)), 15000);

        chrome.stderr.on('data', (chunk) => {
            stderr += chunk.toString();
            const match = stderr.match(/DevTools listening on (ws:\/\/[^\s]+)/);
            if (match) {
                clearTimeout(timer);
                resolve(match[1]);
            }
        });
        chrome.once('exit', (code) => {
            clearTimeout(timer);
            reject(new Error(`Chrome exited early (${code}): ${stderr}`));
        });
    });

    return { chrome, wsUrl };
}

function renderHtml(rawHtml, version) {
    return rawHtml.replace(/data-status-version="[^"]*"/, `data-status-version="${version}"`);
}

function openSse(res, version) {
    res.writeHead(200, {
        'content-type': 'text/event-stream',
        'cache-control': 'no-store',
        connection: 'keep-alive',
        'x-accel-buffering': 'no',
    });
    res.flushHeaders();
    sendSse(res, version);
}

function sendSse(res, version) {
    if (!res.destroyed && !res.writableEnded) {
        res.write(`event: update\ndata: ${JSON.stringify({ version })}\n\n`);
    }
}

function makeState(mode, version) {
    return {
        mode,
        version,
        startedAt: Date.now(),
        htmlRequests: 0,
        htmlTimes: [],
        versionRequests: 0,
        versionTimes: [],
        eventConnections: 0,
        eventTimes: [],
        eventDisconnects: 0,
        connections: new Map(),
    };
}

function summarize(state) {
    const at = (time) => time - state.startedAt;
    return JSON.stringify({
        mode: state.mode,
        version: state.version,
        htmlAt: state.htmlTimes.map(at),
        versionAt: state.versionTimes.map(at),
        eventAt: state.eventTimes.map(at),
        eventConnections: state.eventConnections,
        eventDisconnects: state.eventDisconnects,
    });
}

const rawHtml = await fetch(`${upstream}${statusPath}`).then((response) => {
    if (!response.ok) {
        throw new Error(`GET ${upstream}${statusPath} returned ${response.status}`);
    }
    return response.text();
});
const versionMatch = rawHtml.match(/data-status-version="([^"]*)"/);
if (!versionMatch || !rawHtml.includes('new EventSource(')) {
    throw new Error(`${upstream}${statusPath} is missing the status page SSE script or data-status-version`);
}
const initialVersion = versionMatch[1];

let state = makeState('idle', initialVersion);

async function startProxy(current) {
    const sockets = new Set();
    const server = http.createServer((req, res) => {
        const url = new URL(req.url, 'http://127.0.0.1');

        if (url.pathname === statusPath) {
            current.htmlRequests += 1;
            current.htmlTimes.push(Date.now());
            const body = renderHtml(rawHtml, current.version);
            res.writeHead(200, {
                'content-type': 'text/html; charset=utf-8',
                'cache-control': 'no-store',
            });
            res.end(body);
            return;
        }

        if (url.pathname === versionPath) {
            current.versionRequests += 1;
            current.versionTimes.push(Date.now());
            res.writeHead(200, {
                'content-type': 'application/json',
                'cache-control': 'no-store',
            });
            res.end(JSON.stringify({ version: current.version }));
            return;
        }

        if (url.pathname === eventsPath) {
            current.eventConnections += 1;
            current.eventTimes.push(Date.now());
            const connection = current.eventConnections;
            const entry = { res, closed: false, timer: null };
            current.connections.set(connection, entry);

            const markClosed = () => {
                if (entry.closed) {
                    return;
                }
                entry.closed = true;
                if (entry.timer) {
                    clearTimeout(entry.timer);
                }
                current.eventDisconnects += 1;
                current.connections.delete(connection);
            };
            res.on('close', markClosed);
            req.on('close', markClosed);

            if (current.mode === 'fast') {
                openSse(res, current.version);
            } else if (current.mode === 'reconnect') {
                if (connection === 1) {
                    openSse(res, current.version);
                    entry.timer = setTimeout(() => res.end(), 500);
                } else {
                    openSse(res, current.version);
                }
            }
            // Buffered mode holds the request open without headers or body, like the
            // Stratus gateway buffers long-lived SSE responses.
            return;
        }

        res.writeHead(404, { 'content-type': 'text/plain' });
        res.end('not found');
    });

    server.on('connection', (socket) => {
        sockets.add(socket);
        socket.on('close', () => sockets.delete(socket));
    });

    await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
    const url = `http://127.0.0.1:${server.address().port}`;

    return {
        url,
        close: async () => {
            for (const socket of sockets) {
                socket.destroy();
            }
            await new Promise((resolve) => server.close(resolve));
        },
    };
}

const chromeBinary = findChrome();
if (!chromeBinary) {
    throw new Error('Chrome/Chromium not found; set CHROME_PATH');
}

const profileDir = mkdtempSync(path.join(tmpdir(), 'siren-sse-browser-'));
let chromeProcess;
let browser;

async function createPage() {
    const target = await browser.send('Target.createTarget', { url: 'about:blank' });
    const attached = await browser.send('Target.attachToTarget', { targetId: target.targetId, flatten: true });
    const sessionId = attached.sessionId;

    await browser.send('Page.enable', {}, sessionId);
    await browser.send('Runtime.enable', {}, sessionId);

    return { targetId: target.targetId, sessionId };
}

async function evaluate(page, expression) {
    const result = await browser.send(
        'Runtime.evaluate',
        { expression, returnByValue: true, awaitPromise: true },
        page.sessionId,
    );
    if (result.exceptionDetails) {
        return undefined;
    }
    return result.result.value;
}

async function closePage(page) {
    await browser.send('Target.closeTarget', { targetId: page.targetId }).catch(() => {});
}

async function navigate(page, proxyUrl) {
    await browser.send('Page.navigate', { url: `${proxyUrl}${statusPath}` }, page.sessionId);
}

async function pageVersion(page) {
    return evaluate(page, 'document.body?.dataset?.statusVersion');
}

async function waitForPageVersion(page, version) {
    await waitUntil(async () => (await pageVersion(page)) === version, `page version ${version}`);
}

async function closeConnections(current) {
    for (const entry of current.connections.values()) {
        if (entry.timer) {
            clearTimeout(entry.timer);
        }
        entry.res.destroy();
    }
}

function check(result) {
    const elapsed = result.elapsedMs;
    console.log(`ok - ${result.name}${elapsed === undefined ? '' : ` (${elapsed}ms)`}`);
}

const results = [];

async function fastSseScenario() {
    const current = makeState('fast', initialVersion);
    state = current;
    const proxy = await startProxy(current);
    const page = await createPage();

    try {
        await navigate(page, proxy.url);
        await waitUntil(() => current.htmlRequests >= 1, 'initial page load');
        await waitForPageVersion(page, initialVersion);
        await waitUntil(() => current.eventConnections >= 1, 'SSE connection');

        await sleep(5800);
        assert(current.versionRequests === 0, `fast SSE started polling: ${summarize(current)}`);

        const nextVersion = `${initialVersion}-updated`;
        const started = Date.now();
        current.version = nextVersion;
        for (const entry of current.connections.values()) {
            sendSse(entry.res, nextVersion);
        }

        await waitUntil(() => current.htmlRequests >= 2, 'reload after SSE update');
        await waitForPageVersion(page, nextVersion);
        assert(current.versionRequests === 0, `fast SSE fell back to polling: ${summarize(current)}`);
        results.push({ name: 'fast SSE open stays on SSE', elapsedMs: Date.now() - started });
    } finally {
        await closePage(page);
        await closeConnections(current);
        await proxy.close();
    }
}

async function bufferedSseScenario() {
    const current = makeState('buffered', initialVersion);
    state = current;
    const proxy = await startProxy(current);
    const page = await createPage();

    try {
        const started = Date.now();
        await navigate(page, proxy.url);
        await waitUntil(() => current.htmlRequests >= 1, 'initial page load');
        await waitForPageVersion(page, initialVersion);
        await waitUntil(() => current.eventConnections >= 1, 'buffered SSE connection');

        await waitUntil(() => current.versionRequests >= 1, 'poll after SSE open timeout', 9000);
        const firstPollDelay = current.versionTimes[0] - current.htmlTimes[0];
        assert(firstPollDelay >= 4500, `poll started before the 5s SSE open timeout (${firstPollDelay}ms)`);
        await waitUntil(() => current.eventDisconnects >= 1, 'EventSource closed after timeout', 2000);
        assert(current.htmlRequests === 1, `page reloaded on an unchanged first poll: ${summarize(current)}`);

        await sleep(400);
        assert(current.htmlRequests === 1, `page reloaded without a version change: ${summarize(current)}`);

        const nextVersion = `${initialVersion}-updated`;
        current.version = nextVersion;

        await waitUntil(() => current.versionRequests >= 2, 'second poll', 17000);
        await waitUntil(() => current.htmlRequests >= 2, 'reload after polled version change', 5000);
        await waitForPageVersion(page, nextVersion);
        results.push({ name: 'buffered SSE falls back to /status-version polling', elapsedMs: Date.now() - started });
    } finally {
        await closePage(page);
        await closeConnections(current);
        await proxy.close();
    }
}

async function reconnectSseScenario() {
    const current = makeState('reconnect', initialVersion);
    state = current;
    const proxy = await startProxy(current);
    const page = await createPage();

    try {
        const started = Date.now();
        await navigate(page, proxy.url);
        await waitUntil(() => current.htmlRequests >= 1, 'initial page load');
        await waitForPageVersion(page, initialVersion);
        await waitUntil(() => current.eventConnections >= 1, 'initial SSE connection');
        await waitUntil(() => current.eventDisconnects >= 1, 'server-ended SSE stream', 5000);

        const nextVersion = `${initialVersion}-updated`;
        current.version = nextVersion;

        await waitUntil(() => current.eventConnections >= 2, 'EventSource reconnect', 10000);
        await waitUntil(() => current.htmlRequests >= 2, 'reload after reconnect catch-up', 5000);
        await waitForPageVersion(page, nextVersion);
        assert(current.versionRequests === 0, `SSE reconnect started polling: ${summarize(current)}`);
        results.push({ name: 'SSE reconnect catches up without polling', elapsedMs: Date.now() - started });
    } finally {
        await closePage(page);
        await closeConnections(current);
        await proxy.close();
    }
}

try {
    const launched = await launchChrome(chromeBinary, profileDir);
    chromeProcess = launched.chrome;
    browser = new Cdp(launched.wsUrl);
    await browser.connect();

    console.log(`Siren status page browser harness against ${upstream}${statusPath} (version ${initialVersion})`);
    await fastSseScenario();
    await bufferedSseScenario();
    await reconnectSseScenario();

    for (const result of results) {
        check(result);
    }
    console.log('all status page browser scenarios passed');
} catch (error) {
    console.error(`FAIL - ${error.message}`);
    console.error(`state: ${summarize(state)}`);
    process.exitCode = 1;
} finally {
    if (browser) {
        browser.close();
    }
    if (chromeProcess && chromeProcess.exitCode === null) {
        chromeProcess.kill('SIGTERM');
        await new Promise((resolve) => {
            const timer = setTimeout(() => {
                chromeProcess.kill('SIGKILL');
                resolve();
            }, 3000);
            chromeProcess.once('exit', () => {
                clearTimeout(timer);
                resolve();
            });
        });
    }
    try {
        rmSync(profileDir, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
    } catch {
        // Chrome can still release profile files after exiting; the OS temp dir will clean them up.
    }
}
