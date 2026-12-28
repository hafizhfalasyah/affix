import { useForm } from '@inertiajs/react';
import IconCheck from '@tabler/icons-react/icons/IconCheck';
import IconSearch from '@tabler/icons-react/icons/IconSearch';
import IconSend from '@tabler/icons-react/icons/IconSend';
import { useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';

export type TelegramStatus = 'no_token' | 'no_chat' | 'ready';

export interface TelegramChat {
    id: string;
    name: string;
}

function MissingToken() {
    return (
        <div className="flex flex-col gap-2">
            <p className="font-semibold">Token bot belum ada</p>
            <ol className="list-decimal space-y-1 pl-5">
                <li>
                    Di Telegram, buka <b>@BotFather</b>, kirim <code>/newbot</code>, lalu ikuti petunjuknya.
                </li>
                <li>
                    Tulis token yang diberikan di <code>TELEGRAM_BOT_TOKEN</code> pada berkas <code>.env</code>.
                </li>
                <li>
                    Jalankan ulang <code>laravel dev</code>.
                </li>
            </ol>
            <p>Tanpa token, brief tetap bisa disalin dan dicetak.</p>
        </div>
    );
}

function SendTest() {
    const { post, processing, ...form } = useForm({});
    const errors: Record<string, string | undefined> = form.errors;

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                variant="plain"
                type="button"
                disabled={processing}
                onClick={() => post('/telegram-tests', { preserveScroll: true })}
            >
                <IconSend aria-hidden="true" className="size-5" />
                {processing ? 'Mengirim…' : 'Kirim pesan uji'}
            </Button>
            <FieldError>{errors.telegram_test}</FieldError>
        </div>
    );
}

function FoundChat({ chat, onChosen }: { chat: TelegramChat; onChosen: () => void }) {
    const { put, processing, errors } = useForm({ chat_id: chat.id });

    return (
        <li className="flex flex-wrap items-center justify-between gap-x-6 border-t border-hair py-2">
            <span className="min-w-0 wrap-anywhere">{chat.name}</span>
            <Button
                variant="plain"
                type="button"
                disabled={processing}
                onClick={() => put('/telegram-chat', { preserveScroll: true, onSuccess: onChosen })}
            >
                <IconCheck aria-hidden="true" className="size-5" />
                {processing ? 'Menyimpan…' : 'Pakai chat ini'}
                <span className="sr-only">, {chat.name}</span>
            </Button>
            <FieldError>{errors.chat_id}</FieldError>
        </li>
    );
}

export function TelegramConnection({ status }: { status: TelegramStatus }) {
    const statusRef = useRef<HTMLDivElement>(null);
    // Kept here, because the next reload of the page's data drops the flash...
    const [chats, setChats] = useState<TelegramChat[]>();
    const { post, processing, ...form } = useForm({});
    const errors: Record<string, string | undefined> = form.errors;

    if (status === 'no_token') {
        return <MissingToken />;
    }

    const search = () => {
        setChats(undefined);
        post('/telegram-chat-searches', {
            preserveScroll: true,
            onSuccess: ({ flash }) => setChats(flash.telegram_chats),
        });
    };

    // The button that was pressed disappears with the list...
    const finish = () => {
        setChats(undefined);
        statusRef.current?.focus();
    };

    return (
        <>
            <div ref={statusRef} role="status" tabIndex={-1} className="flex flex-col gap-1 outline-none">
                {status === 'ready' ? (
                    <p className="font-semibold">Chat sudah dipilih</p>
                ) : (
                    <>
                        <p className="font-semibold">Chat belum dipilih</p>
                        <p>
                            Buka bot Anda di Telegram, tekan Mulai, lalu kirim <code>halo</code>. Setelah itu cari
                            chatnya di sini.
                        </p>
                    </>
                )}
            </div>
            <div className="flex flex-wrap items-start gap-x-8 gap-y-2">
                {status === 'ready' && <SendTest />}
                <div className="flex flex-col items-start gap-2">
                    <Button variant="plain" type="button" disabled={processing} onClick={search}>
                        <IconSearch aria-hidden="true" className="size-5" />
                        {processing ? 'Mencari…' : status === 'ready' ? 'Cari chat lain' : 'Cari chat'}
                    </Button>
                    <FieldError>{errors.telegram_search}</FieldError>
                </div>
            </div>
            <div role="status" className="flex flex-col gap-2 empty:hidden">
                {chats?.length === 0 && (
                    <>
                        <p className="font-semibold">Belum ada chat yang masuk</p>
                        <p>
                            Buka bot Anda di Telegram, tekan Mulai, kirim <code>halo</code>, lalu cari lagi. Telegram
                            hanya menyimpan pesan 24 jam terakhir.
                        </p>
                    </>
                )}
                {chats && chats.length > 0 && <p className="font-semibold">Pilih chat Anda</p>}
            </div>
            {chats && chats.length > 0 && (
                <ul>
                    {chats.map((chat) => (
                        <FoundChat key={chat.id} chat={chat} onChosen={finish} />
                    ))}
                </ul>
            )}
        </>
    );
}
