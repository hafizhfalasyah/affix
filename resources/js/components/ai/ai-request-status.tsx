import { useForm, usePoll } from '@inertiajs/react';
import IconAlertCircle from '@tabler/icons-react/icons/IconAlertCircle';
import IconCheck from '@tabler/icons-react/icons/IconCheck';
import IconCopy from '@tabler/icons-react/icons/IconCopy';
import IconRefresh from '@tabler/icons-react/icons/IconRefresh';
import { type FormEvent, useEffect, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';
import { TextArea } from '@/components/ui/text-area';
import { formatDateTime } from '@/lib/date';

export interface AiRequest {
    id: number;
    purpose_label: string;
    status: 'pending' | 'succeeded' | 'failed' | 'pasted';
    status_label: string;
    message: string | null;
    created_at: string;
    can_retry: boolean;
    copy_text: string | null;
}

const POLL_MS = 2000;
const SLOW_MS = 20_000;

/** Reload the page's data until the answer arrives. `true` once the wait is longer than usual. */
function useWaiting(request: AiRequest | null) {
    const [slowId, setSlowId] = useState<number>();
    const { start, stop } = usePoll(POLL_MS, {}, { autoStart: false });
    const pending = request?.status === 'pending';
    const id = request?.id;
    const createdAt = request?.created_at;

    useEffect(() => {
        if (!pending || !createdAt) {
            return;
        }
        start();
        const timer = window.setTimeout(() => setSlowId(id), Date.parse(createdAt) + SLOW_MS - Date.now());
        return () => {
            stop();
            window.clearTimeout(timer);
        };
    }, [pending, id, createdAt, start, stop]);

    return pending && slowId === id;
}

function CopyPaste({ id, copyText, onSaved }: { id: number; copyText: string; onSaved: () => void }) {
    const [copied, setCopied] = useState<boolean>();
    const { data, setData, post, processing, errors } = useForm({ answer: '' });

    const copy = async () => {
        try {
            await navigator.clipboard.writeText(copyText);
            setCopied(true);
        } catch {
            setCopied(false);
        }
    };

    const save = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const form = event.currentTarget;
        post(`/ai-requests/${id}/paste`, {
            preserveScroll: true,
            onSuccess: onSaved,
            onError: () => form.querySelector<HTMLElement>('#answer')?.focus(),
        });
    };

    return (
        <form onSubmit={save} noValidate className="flex flex-col gap-6">
            <div className="flex flex-col items-start gap-2">
                <p className="font-semibold">Pakai AI lain</p>
                <p>Salin prompt ini ke aplikasi AI apa saja, lalu tempel jawabannya di sini.</p>
                <Button variant="plain" type="button" onClick={copy}>
                    <IconCopy aria-hidden="true" className="size-5" />
                    Salin prompt
                </Button>
                <p role="status" className="text-sm empty:hidden">
                    {copied === true && 'Prompt tersalin.'}
                    {copied === false && 'Browser menolak menyalin. Salin sendiri dari kolom di bawah.'}
                </p>
            </div>
            {copied === false && (
                <TextArea
                    id={`prompt-${id}`}
                    label="Prompt"
                    readOnly
                    value={copyText}
                    onFocus={(event) => event.target.select()}
                />
            )}
            <TextArea
                id="answer"
                label="Tempel jawaban AI"
                hint="Tempel seluruh jawabannya. Teks di luar JSON diabaikan."
                required
                maxLength={50_000}
                spellCheck={false}
                value={data.answer}
                error={errors.answer}
                onChange={(event) => setData('answer', event.target.value)}
            />
            <div>
                <Button variant="plain" type="submit" disabled={processing}>
                    <IconCheck aria-hidden="true" className="size-5" />
                    {processing ? 'Menyimpan…' : 'Simpan jawaban'}
                </Button>
            </div>
        </form>
    );
}

function Retry({ id, onSent }: { id: number; onSent: () => void }) {
    const { post, processing, ...form } = useForm({});
    const errors: Record<string, string | undefined> = form.errors;

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                variant="plain"
                type="button"
                disabled={processing}
                onClick={() => post(`/ai-requests/${id}/retry`, { preserveScroll: true, onSuccess: onSent })}
            >
                <IconRefresh aria-hidden="true" className="size-5" />
                {processing ? 'Mengirim…' : 'Coba lagi'}
            </Button>
            <FieldError>{errors.ai_request}</FieldError>
        </div>
    );
}

export function AiRequestStatus({ request }: { request: AiRequest | null }) {
    const statusRef = useRef<HTMLDivElement>(null);
    const slow = useWaiting(request);

    // The button that was pressed disappears with the old status...
    const focusStatus = () => statusRef.current?.focus();

    return (
        <div className="flex flex-col gap-6">
            <div ref={statusRef} role="status" tabIndex={-1} className="flex flex-col gap-1 outline-none">
                {request ? (
                    <>
                        <p className="flex gap-2 font-semibold">
                            {request.status === 'failed' && (
                                <IconAlertCircle aria-hidden="true" className="size-6 shrink-0 text-mark" />
                            )}
                            {request.purpose_label}: {request.status_label.toLowerCase()}
                        </p>
                        {request.message && <p>{request.message}</p>}
                        {slow && (
                            <p>
                                Lebih lama dari biasanya. Pastikan <code>laravel dev</code> masih berjalan di
                                PowerShell.
                            </p>
                        )}
                        <p className="text-sm text-muted">{formatDateTime(request.created_at)}</p>
                    </>
                ) : (
                    <p>Belum ada permintaan ke AI.</p>
                )}
            </div>
            {request?.can_retry && <Retry key={`retry-${request.id}`} id={request.id} onSent={focusStatus} />}
            {request?.copy_text && (request.status === 'failed' || slow) && (
                <CopyPaste
                    key={`paste-${request.id}`}
                    id={request.id}
                    copyText={request.copy_text}
                    onSaved={focusStatus}
                />
            )}
        </div>
    );
}
