import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button } from '@/components/ui/button';
import { TextArea } from '@/components/ui/text-area';

interface Props {
    action: string;
    /** The name the server reads the text by. */
    field?: 'reason' | 'note';
    label?: string;
    hint: string;
    submit: string;
    submitting: string;
    onDone?: () => void;
}

/** A step back that needs an explanation. The text is sent by POST, so it never ends up in a URL. */
export function ReasonForm({ action, field = 'reason', label = 'Alasan', hint, submit, submitting, onDone }: Props) {
    const { data, setData, post, processing, errors } = useForm<Record<string, string>>({ [field]: '' });

    const send = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const form = event.currentTarget;
        post(action, {
            preserveScroll: 'errors',
            onSuccess: onDone,
            onError: (refused) => {
                if (refused[field]) {
                    form.querySelector<HTMLElement>(`#${field}`)?.focus();
                }
            },
        });
    };

    return (
        <form onSubmit={send} noValidate className="flex flex-col gap-6">
            <TextArea
                id={field}
                label={label}
                hint={hint}
                required
                maxLength={1000}
                value={data[field]}
                error={errors[field]}
                onChange={(event) => setData(field, event.target.value)}
            />
            <div>
                <Button variant="plain" type="submit" disabled={processing}>
                    {processing ? submitting : submit}
                </Button>
            </div>
        </form>
    );
}
