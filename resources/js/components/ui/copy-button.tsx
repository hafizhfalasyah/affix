import IconCopy from '@tabler/icons-react/icons/IconCopy';
import { useId, useState } from 'react';

import { Button } from '@/components/ui/button';
import { TextArea } from '@/components/ui/text-area';

interface Props {
    /** What is copied, such as "Narasi". */
    label: string;
    text: string;
}

export function CopyButton({ label, text }: Props) {
    const id = useId();
    const [copied, setCopied] = useState<boolean>();

    const copy = async () => {
        try {
            await navigator.clipboard.writeText(text);
            setCopied(true);
        } catch {
            setCopied(false);
        }
    };

    return (
        <div className="flex flex-col items-start gap-2">
            <Button variant="plain" type="button" onClick={copy}>
                <IconCopy aria-hidden="true" className="size-5" />
                Salin {label.toLowerCase()}
            </Button>
            <p role="status" className="text-sm empty:hidden">
                {copied === true && `${label} tersalin.`}
                {copied === false && 'Browser menolak menyalin. Salin sendiri dari kolom di bawah.'}
            </p>
            {copied === false && (
                <div className="w-full">
                    <TextArea id={id} label={label} readOnly value={text} onFocus={(event) => event.target.select()} />
                </div>
            )}
        </div>
    );
}
