import '@inertiajs/core';

import type { TelegramChat } from '@/components/settings/telegram-connection';

declare module '@inertiajs/core' {
    interface InertiaConfig {
        flashDataType: {
            notice?: string;
            telegram_chats?: TelegramChat[];
        };
        sharedPageProps: {
            owner: { name: string } | null;
        };
    }
}
