import { createFileRoute } from '@tanstack/react-router'

import { AppShell } from '@/components/layout/AppShell'
import { LoginPage } from '@/features/auth/pages/LoginPage'
import { requireLoggedOut } from '@/features/auth/lib/guards'

export const Route = createFileRoute('/login/')({
  beforeLoad: requireLoggedOut,
  component: () => (
    <AppShell>
      <LoginPage />
    </AppShell>
  ),
})
