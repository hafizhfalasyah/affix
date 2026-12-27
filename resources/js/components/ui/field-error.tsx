import IconAlertCircle from '@tabler/icons-react/icons/IconAlertCircle';

interface Props {
    id?: string;
    children?: string;
}

export function FieldError({ id, children }: Props) {
    return (
        <p id={id} role="alert" className="flex gap-2 text-sm wrap-anywhere whitespace-pre-line empty:-mt-2">
            {children && (
                <>
                    <IconAlertCircle aria-hidden="true" className="size-5 shrink-0 text-mark" />
                    {children}
                </>
            )}
        </p>
    );
}
