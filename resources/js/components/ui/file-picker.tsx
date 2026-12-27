import type { ChangeEvent } from 'react';

interface Props {
    children: string;
    accept: string;
    multiple?: boolean;
    variant?: keyof typeof variants;
    uploading: boolean;
    /** How much has left the browser. The server still has to store the file after 100. */
    percentage?: number;
    /** The element that shows what is wrong with the files. */
    errorId: string;
    onPick: (files: File[]) => void;
}

const variants = {
    primary: 'bg-ink text-sheet',
    outline: 'border border-muted',
};

export function FilePicker({
    children,
    accept,
    multiple,
    variant = 'outline',
    uploading,
    percentage = 0,
    errorId,
    onPick,
}: Props) {
    const pick = (event: ChangeEvent<HTMLInputElement>) => {
        const files = [...(event.target.files ?? [])];
        // Without this, choosing the same file again would not count as a change...
        event.target.value = '';
        if (files.length > 0) {
            onPick(files);
        }
    };

    return (
        <label
            aria-disabled={uploading}
            className={`flex min-h-14 cursor-pointer items-center self-start rounded-control px-6 font-semibold has-focus-visible:outline-3 has-focus-visible:outline-offset-4 has-focus-visible:outline-ink aria-disabled:cursor-progress aria-disabled:opacity-60 ${variants[variant]}`}
        >
            <input
                type="file"
                multiple={multiple}
                accept={accept}
                // The native attribute would drop the keyboard focus...
                aria-disabled={uploading}
                onClick={(event) => {
                    if (uploading) {
                        event.preventDefault();
                    }
                }}
                aria-describedby={errorId}
                onChange={pick}
                className="sr-only"
            />
            {uploading ? (percentage < 100 ? `Mengunggah… ${percentage}%` : 'Menyimpan…') : children}
        </label>
    );
}
