import { usePoll } from '@inertiajs/react';
import { useEffect, useState } from 'react';

const POLL_MS = 2000;
const SLOW_MS = 20_000;

/**
 * Reload the page's data while background work that began at `startedAt` runs. Pass `null` once it ends.
 * `true` once the wait is longer than usual.
 */
export function useWaiting(startedAt: string | null) {
    const [slowSince, setSlowSince] = useState<string>();
    const { start, stop } = usePoll(POLL_MS, {}, { autoStart: false });

    useEffect(() => {
        if (!startedAt) {
            return;
        }
        start();
        const timer = window.setTimeout(() => setSlowSince(startedAt), Date.parse(startedAt) + SLOW_MS - Date.now());
        return () => {
            stop();
            window.clearTimeout(timer);
        };
    }, [startedAt, start, stop]);

    return startedAt !== null && slowSince === startedAt;
}
