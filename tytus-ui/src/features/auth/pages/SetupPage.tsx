import { AuthLayout } from '@/features/auth/components/AuthLayout'
import { SetupForm } from '@/features/auth/forms/SetupForm'

export function SetupPage() {
  return (
    <AuthLayout title="Set up this Tytus node">
      <SetupForm />
    </AuthLayout>
  )
}
