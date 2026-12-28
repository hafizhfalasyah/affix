import { Link, useForm } from '@inertiajs/react';
import IconAlertCircle from '@tabler/icons-react/icons/IconAlertCircle';
import IconSend from '@tabler/icons-react/icons/IconSend';
import { useId } from 'react';

import type { TelegramStatus } from '@/components/settings/telegram-connection';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';
import { formatDateTime } from '@/lib/date';
import { useWaiting } from '@/lib/waiting';

export interface Delivery {
    status: 'sending' | 'sent' | 'failed';
    sent: number;
    total: number;
    message: string | null;
    started_at: string;
}

interface Props {
    briefId: number;
    telegram: TelegramStatus;
    delivery: Delivery | null;
}

const missing = {
    no_token: 'Bot Telegram belum disambungkan.',
    no_chat: 'Chat Telegram belum dipilih.',
};

const labels = {
    sending: 'Mengirim…',
    sent: 'Kirim lagi ke Telegram',
    failed: 'Kirim sisanya',
};

export function TelegramDelivery({ briefId, telegram, delivery }: Props) {
    const reasonId = useId();
    const { post, processing, ...form } = useForm({});
    const errors: Record<string, string | undefined> = form.errors;
    const status = processing ? 'sending' : delivery?.status;
    const slow = useWaiting(delivery?.status === 'sending' ? delivery.started_at : null);

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                variant="plain"
                type="button"
                disabled={telegram !== 'ready' || status === 'sending'}
                aria-describedby={telegram === 'ready' ? undefined : reasonId}
                onClick={() => post(`/briefs/${briefId}/telegram-deliveries`, { preserveScroll: true })}
            >
                <IconSend aria-hidden="true" className="size-5" />
                {status ? labels[status] : 'Kirim ke Telegram'}
            </Button>
            {telegram !== 'ready' && (
                <p id={reasonId}>
                    {missing[telegram]}{' '}
                    <Link href="/settings" className="font-semibold underline underline-offset-4">
                        Buka Pengaturan
                    </Link>
                </p>
            )}
            <div role="status" className="flex flex-col gap-1 empty:hidden">
                {delivery && (
                    <>
                        {delivery.status === 'sending' && (
                            <p>
                                Mengirim pesan {delivery.sent + 1} dari {delivery.total}
                            </p>
                        )}
                        {delivery.status === 'sent' && <p>{delivery.total} pesan terkirim ke Telegram.</p>}
                        {delivery.status === 'failed' && (
                            <p className="flex gap-2">
                                <IconAlertCircle aria-hidden="true" className="size-6 shrink-0 text-mark" />
                                {delivery.message}
                            </p>
                        )}
                        {slow && (
                            <p>
                                Lebih lama dari biasanya. Kalau Telegram meminta jeda, pengiriman lanjut sendiri.
                                Pastikan <code>laravel dev</code> masih berjalan di PowerShell.
                            </p>
                        )}
                        <p className="text-sm text-muted">{formatDateTime(delivery.started_at)}</p>
                    </>
                )}
            </div>
            <FieldError>{errors.telegram}</FieldError>
        </div>
    );
}
