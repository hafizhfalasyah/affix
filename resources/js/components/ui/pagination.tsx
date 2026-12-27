import { ButtonLink } from '@/components/ui/button';

/** One page of a list, as the server sends it. */
export interface Paginated<Row> {
    data: Row[];
    current_page: number;
    last_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}

export function Pagination({ page }: { page: Paginated<unknown> }) {
    if (page.last_page <= 1) {
        return null;
    }

    return (
        <nav aria-label="Halaman" className="flex flex-wrap items-center gap-x-8 gap-y-2 border-t border-hair pt-5">
            {page.prev_page_url && (
                <ButtonLink variant="plain" href={page.prev_page_url}>
                    Sebelumnya
                </ButtonLink>
            )}
            <p className="text-muted">
                Halaman {page.current_page} dari {page.last_page}
            </p>
            {page.next_page_url && (
                <ButtonLink variant="plain" href={page.next_page_url}>
                    Berikutnya
                </ButtonLink>
            )}
        </nav>
    );
}
