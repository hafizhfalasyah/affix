import { Form } from '@inertiajs/react';
import { type ReactNode, useId, useRef } from 'react';

import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';

interface Props {
    /** The `DELETE` route to call once the owner agrees. */
    action: string;
    trigger: ReactNode;
    title: string;
    confirm: string;
    children: ReactNode;
    onDeleted?: () => void;
}

export function ConfirmDialog({ action, trigger, title, confirm, children, onDeleted }: Props) {
    const titleId = useId();
    const dialogRef = useRef<HTMLDialogElement>(null);
    const cancelRef = useRef<HTMLButtonElement>(null);

    const open = () => {
        dialogRef.current?.showModal();
        // The browser would focus the first button, where a second Enter deletes at once...
        cancelRef.current?.focus();
    };

    return (
        <>
            <Button variant="plain" type="button" onClick={open}>
                {trigger}
            </Button>
            <dialog
                ref={dialogRef}
                aria-labelledby={titleId}
                className="m-auto w-md max-w-[calc(100vw-2.5rem)] rounded-control border border-hair bg-sheet p-6 text-ink backdrop:bg-ground/80 md:p-8"
            >
                <Form action={action} method="delete" options={{ preserveScroll: true }} onSuccess={onDeleted}>
                    {({ errors, processing }) => (
                        <div className="flex flex-col gap-4">
                            <h2 id={titleId} className="text-lead font-semibold">
                                {title}
                            </h2>
                            <div className="wrap-anywhere">{children}</div>
                            <FieldError>{Object.values(errors)[0]}</FieldError>
                            <div className="flex flex-wrap items-center gap-x-6 gap-y-3">
                                <Button type="submit" disabled={processing}>
                                    {processing ? 'Menghapus…' : confirm}
                                </Button>
                                <Button
                                    ref={cancelRef}
                                    variant="plain"
                                    type="button"
                                    onClick={() => dialogRef.current?.close()}
                                >
                                    Batal
                                </Button>
                            </div>
                        </div>
                    )}
                </Form>
            </dialog>
        </>
    );
}
