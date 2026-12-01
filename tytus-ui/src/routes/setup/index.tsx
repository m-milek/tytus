import { createFileRoute } from '@tanstack/react-router'

import { AppShell } from '@/components/layout/AppShell'
import { SetupPage } from '@/features/auth/pages/SetupPage'
import { requireNoSetup } from '@/features/auth/lib/guards'

export const Route = createFileRoute('/setup/')({
  beforeLoad: requireNoSetup,
  component: () => (
    <AppShell>
      <SetupPage />
    </AppShell>
  ),
})
