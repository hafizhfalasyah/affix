import '@inertiajs/core';

declare module '@inertiajs/core' {
    interface InertiaConfig {
        flashDataType: {
            notice?: string;
        };
        sharedPageProps: {
            owner: { name: string } | null;
        };
    }
}
