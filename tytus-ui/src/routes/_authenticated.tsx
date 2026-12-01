import { Outlet, createFileRoute } from '@tanstack/react-router'

import { AppShell } from '@/components/layout/AppShell'
import { requireSession } from '@/features/auth/lib/guards'

export const Route = createFileRoute('/_authenticated')({
  beforeLoad: requireSession,
  component: AuthenticatedLayout,
})

function AuthenticatedLayout() {
  return (
    <AppShell isLoggedIn>
      <Outlet />
    </AppShell>
  )
}
