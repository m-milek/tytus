import { AuthLayout } from '@/features/auth/components/AuthLayout'
import { LoginForm } from '@/features/auth/forms/LoginForm'

export function LoginPage() {
  return (
    <AuthLayout title="Log in">
      <LoginForm />
    </AuthLayout>
  )
}
