import { redirect } from '@tanstack/react-router'

import { AuthApi } from '@/features/auth/auth-api'

export async function requireSession() {
  if (!(await AuthApi.isNodeSetUp())) {
    throw redirect({ to: '/setup' })
  }
  if (!(await AuthApi.hasSession())) {
    throw redirect({ to: '/login' })
  }
}

export async function requireLoggedOut() {
  if (!(await AuthApi.isNodeSetUp())) {
    throw redirect({ to: '/setup' })
  }
  if (await AuthApi.hasSession()) {
    throw redirect({ to: '/' })
  }
}

export async function requireNoSetup() {
  if (await AuthApi.isNodeSetUp()) {
    throw redirect({ to: '/login' })
  }
}
